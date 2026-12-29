"""Exercise actual package tools with a tiny ELF fixture; no app rebuild required."""

import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import unittest
import zipfile


ROOT = Path(__file__).resolve().parents[2]
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
DEB_VERSION = VERSION.replace("-", "~", 1)


@unittest.skipUnless(all(shutil.which(x) for x in ("cc", "dpkg-deb", "dpkg-shlibdeps")),
                     "requires a Debian-compatible packaging environment")
class ReleasePackages(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="sawdraft-package-test-")
        self.addCleanup(self.temp.cleanup)
        self.work = Path(self.temp.name)
        self.binary = self.work / "sawdraft"
        source = self.work / "fixture.c"
        source.write_text('int main(void) { return 0; }\n')
        subprocess.run(["cc", str(source), "-o", str(self.binary)], check=True)
        self.env = dict(os.environ, GITHUB_SHA="a" * 40)

    def package(self, script="package_deb.py", *args, success=True):
        result = subprocess.run(
            [sys.executable, str(ROOT / "tools" / script), "--binary", str(self.binary),
             "--output", str(self.work / "dist"), *args], env=self.env,
            text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        if success:
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        else:
            self.assertNotEqual(result.returncode, 0)
        return result

    def field(self, deb, name):
        return subprocess.check_output(["dpkg-deb", "--field", str(deb), name], text=True).strip()

    def test_installer_layout_metadata_and_checksums(self):
        old_mask = os.umask(0o077)
        try:
            self.package("package_deb.py", "--tag", f"v{VERSION}")
        finally:
            os.umask(old_mask)
        deb = self.work / "dist" / f"sawdraft_{DEB_VERSION}_amd64.deb"
        self.assertEqual(self.field(deb, "Package"), "sawdraft")
        self.assertEqual(self.field(deb, "Version"), DEB_VERSION)
        self.assertEqual(self.field(deb, "Architecture"), "amd64")
        self.assertIn("libc6 (>=", self.field(deb, "Depends"))
        for library in ("libegl1", "libxkbcommon0", "libwayland-client0"):
            self.assertIn(library, self.field(deb, "Depends"))
        self.assertIn("xdg-desktop-portal", self.field(deb, "Recommends"))
        extracted = self.work / "extracted"
        subprocess.run(["dpkg-deb", "--raw-extract", str(deb), str(extracted)], check=True)
        binary = extracted / "usr/bin/sawdraft"
        self.assertEqual(binary.read_bytes(), self.binary.read_bytes())
        self.assertEqual(binary.stat().st_mode & 0o777, 0o755)
        self.assertEqual((extracted / "usr/share/applications").stat().st_mode & 0o777, 0o755)
        for filename in ("usr/share/applications/io.github.buddylindsey.sawdraft.desktop",
                         "usr/share/mime/packages/io.github.buddylindsey.sawdraft.xml",
                         "usr/share/icons/hicolor/scalable/apps/io.github.buddylindsey.sawdraft.svg",
                         "usr/share/doc/sawdraft/examples/crown-styles.cabinet.json",
                         "usr/share/doc/sawdraft/copyright",
                         "usr/share/doc/sawdraft/licenses/LiberationSans-LICENSE.txt"):
            self.assertTrue((extracted / filename).is_file(), filename)
        desktop = (extracted / "usr/share/applications/io.github.buddylindsey.sawdraft.desktop").read_text()
        self.assertIn("Exec=sawdraft --project %f\n", desktop)
        self.assertIn("TryExec=sawdraft\n", desktop)
        self.assertIn("MimeType=application/x-sawdraft-project;", desktop)
        self.assertIn("shared-mime-info", self.field(deb, "Depends"))
        if shutil.which("update-mime-database") and shutil.which("gio"):
            mime = extracted / "usr/share/mime"
            subprocess.run(["update-mime-database", str(mime)], check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            for name in ("My house.cabinet", "Old house.cabinet.json"):
                sample = self.work / name
                sample.write_text('{"name":"House"}')
                info = subprocess.check_output(["gio", "info", "-a", "standard::content-type", str(sample)],
                    env=dict(self.env, XDG_DATA_HOME=str(extracted / "usr/share")), text=True)
                self.assertIn("application/x-sawdraft-project", info)
        for line in (extracted / "DEBIAN/md5sums").read_text().splitlines():
            digest, filename = line.split("  ", 1)
            self.assertEqual(hashlib.md5((extracted / filename).read_bytes()).hexdigest(), digest)
        expected = hashlib.sha256(deb.read_bytes()).hexdigest()
        self.assertEqual(deb.with_name(deb.name + ".sha256").read_text(), f"{expected}  {deb.name}\n")
        listing = subprocess.check_output(["dpkg-deb", "--contents", str(deb)], text=True)
        self.assertTrue(all("root/root" in line for line in listing.splitlines()))

    def test_manual_build_sorts_before_release(self):
        self.package()
        deb = next((self.work / "dist").glob("*.deb"))
        version = self.field(deb, "Version")
        self.assertEqual(version, f"{DEB_VERSION}~build.aaaaaaa")
        subprocess.run(["dpkg", "--compare-versions", version, "lt", DEB_VERSION], check=True)

    def test_reject_wrong_tag_and_wrong_architecture(self):
        result = self.package("package_deb.py", "--tag", "v999.0.0", success=False)
        self.assertIn("matching Cargo.toml", result.stderr)
        data = bytearray(self.binary.read_bytes())
        data[18:20] = b"\xb7\x00"  # AArch64, not the claimed amd64 architecture.
        self.binary.write_bytes(data)
        result = self.package(success=False)
        self.assertIn("x86_64 ELF", result.stderr)
        self.assertFalse((self.work / "dist").exists())

    def test_existing_archives_keep_notices_and_executable(self):
        self.package("package_release.py", "--platform", "linux", "--tag", f"v{VERSION}")
        with tarfile.open(next((self.work / "dist").glob("*.tar.gz"))) as archive:
            binary = next(p for p in archive.getmembers() if p.name.endswith("/sawdraft"))
            self.assertEqual(binary.mode & 0o777, 0o755)
            self.assertTrue(any(p.name.endswith("/BUILD-INFO.txt") for p in archive.getmembers()))
        self.binary.write_bytes(b"MZpackaging-test-fixture")
        self.package("package_release.py", "--platform", "windows", "--tag", f"v{VERSION}")
        with zipfile.ZipFile(next((self.work / "dist").glob("*.zip"))) as archive:
            self.assertTrue(any(n.endswith("/WINDOWS_NOTICE.md") for n in archive.namelist()))
            self.assertTrue(any(n.endswith("/sawdraft.exe") for n in archive.namelist()))


if __name__ == "__main__":
    unittest.main()
