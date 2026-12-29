"""Build an amd64 Debian installer from a native GUI binary (Python 3.11+)."""

import argparse
import hashlib
from pathlib import Path
import shutil
import subprocess
import tempfile

from package_release import release_metadata, write_checksum


# eframe/winit load these at runtime, so dpkg-shlibdeps cannot discover them all.
DESKTOP_DEPENDS = (
    "libegl1", "libgl1", "libx11-6", "libx11-xcb1", "libxcb1",
    "libxcb-render0", "libxcb-shape0", "libxcb-xfixes0", "libxcursor1",
    "libxi6", "libxrandr2", "libxkbcommon0", "libxkbcommon-x11-0",
    "libwayland-client0", "libwayland-cursor0", "libwayland-egl1",
    "shared-mime-info", "desktop-file-utils",
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--tag", default="")
    parser.add_argument("--output", type=Path, default=Path("dist"))
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    try:
        version, tag, commit = release_metadata(root, args.tag)
    except ValueError as error:
        parser.error(str(error))
    with args.binary.open("rb") as source:
        header = source.read(20)
    if header[:6] != b"\x7fELF\x02\x01" or header[18:20] != b"\x3e\x00":
        parser.error("Debian package requires a little-endian x86_64 ELF executable")
    if subprocess.check_output(["dpkg", "--print-architecture"], text=True).strip() != "amd64":
        parser.error("Build the amd64 Debian package in an amd64 Debian environment")

    deb_version = version.replace("-", "~", 1)
    if not args.tag:
        deb_version += f"~build.{commit[:7] or 'local'}"
    subprocess.run(["dpkg", "--validate-version", deb_version], check=True)
    args.output.mkdir(parents=True, exist_ok=True)
    archive = args.output.resolve() / f"sawdraft_{deb_version}_amd64.deb"

    with tempfile.TemporaryDirectory(prefix="sawdraft-deb-") as staging:
        work = Path(staging)
        package = work / "package"
        control = package / "DEBIAN"
        doc = package / "usr/share/doc/sawdraft"
        for path in (control, doc, package / "usr/bin", package / "usr/share/applications",
                     package / "usr/share/icons/hicolor/scalable/apps", package / "usr/share/mime/packages", doc / "licenses"):
            path.mkdir(parents=True, exist_ok=True)
        shutil.copy2(args.binary, package / "usr/bin/sawdraft")
        (package / "usr/bin/sawdraft").chmod(0o755)
        shutil.copy2(root / "packaging/debian/io.github.buddylindsey.sawdraft.desktop",
                     package / "usr/share/applications/io.github.buddylindsey.sawdraft.desktop")
        shutil.copy2(root / "packaging/debian/io.github.buddylindsey.sawdraft.svg",
                     package / "usr/share/icons/hicolor/scalable/apps/io.github.buddylindsey.sawdraft.svg")
        shutil.copy2(root / "packaging/debian/io.github.buddylindsey.sawdraft.xml",
                     package / "usr/share/mime/packages/io.github.buddylindsey.sawdraft.xml")
        shutil.copy2(root / "LICENSE", doc / "copyright")
        shutil.copy2(root / "assets/fonts/LICENSE.txt", doc / "licenses/LiberationSans-LICENSE.txt")
        shutil.copy2(root / "docs/releases/DEBIAN_README.md", doc / "README.md")
        shutil.copytree(root / "examples", doc / "examples")
        (doc / "BUILD-INFO.txt").write_text(
            f"SawDraft {version}\nTag: {tag}\nCommit: {commit or 'local build'}\n"
            f"Platform: Debian amd64\nPackage version: {deb_version}\n", encoding="utf-8")

        # Let Debian derive exact linked-library version constraints from this ELF.
        (work / "debian").mkdir()
        (work / "debian/control").write_text(
            "Source: sawdraft\nSection: graphics\nPriority: optional\n"
            "Maintainer: Buddy Lindsey <buddylindsey@users.noreply.github.com>\n\n"
            "Package: sawdraft\nArchitecture: amd64\nDescription: Offline cabinet designer\n",
            encoding="utf-8")
        shlibs = subprocess.check_output(
            ["dpkg-shlibdeps", "-O", f"-e{package / 'usr/bin/sawdraft'}"], cwd=work, text=True)
        linked = next(line.removeprefix("shlibs:Depends=") for line in shlibs.splitlines()
                      if line.startswith("shlibs:Depends="))
        depends = ", ".join(filter(None, (linked, *DESKTOP_DEPENDS)))
        size = (sum(p.stat().st_size for p in (package / "usr").rglob("*") if p.is_file()) + 1023) // 1024
        (control / "control").write_text(
            f"Package: sawdraft\nVersion: {deb_version}\nArchitecture: amd64\n"
            "Maintainer: Buddy Lindsey <buddylindsey@users.noreply.github.com>\n"
            "Section: graphics\nPriority: optional\n"
            f"Installed-Size: {size}\nDepends: {depends}\n"
            "Recommends: xdg-desktop-portal, xdg-desktop-portal-gtk | xdg-desktop-portal-kde | xdg-desktop-portal-gnome\n"
            "Homepage: https://sawdraft.com\n"
            "Description: Offline cabinet and built-in design for DIYers\n"
            " Design cabinet elevations, create building and cutting plans, and\n"
            " prepare material shopping lists without an account or network service.\n",
            encoding="utf-8")
        sums = []
        for path in sorted((package / "usr").rglob("*")):
            if path.is_file():
                with path.open("rb") as source:
                    digest = hashlib.file_digest(source, "md5").hexdigest()
                sums.append(f"{digest}  {path.relative_to(package).as_posix()}\n")
                if path != package / "usr/bin/sawdraft":
                    path.chmod(0o644)
        (control / "md5sums").write_text("".join(sums), encoding="utf-8")
        for path in (package, *package.rglob("*")):
            if path.is_dir():
                path.chmod(0o755)
        for path in control.iterdir():
            path.chmod(0o644)
        subprocess.run(["dpkg-deb", "--root-owner-group", "--build", str(package), str(archive)], check=True)
    write_checksum(archive)
    print(archive)


if __name__ == "__main__":
    main()
