"""Package a native release binary with examples, notices and licenses (Python 3.11+)."""

import argparse
import hashlib
import os
from pathlib import Path
import re
import shutil
import tarfile
import tempfile
import tomllib
import zipfile


def release_metadata(root, requested_tag):
    """Keep archive and installer versions tied to the same checked-out source."""
    with (root / "Cargo.toml").open("rb") as source:
        version = tomllib.load(source)["package"]["version"]
    if requested_tag and requested_tag not in (version, f"v{version}"):
        raise ValueError(f"Release tag must be {version} or v{version}, matching Cargo.toml")
    commit = os.environ.get("GITHUB_SHA", "")
    if commit and not re.fullmatch(r"[0-9a-fA-F]{40,64}", commit):
        raise ValueError("GITHUB_SHA must be a hexadecimal commit ID")
    tag = requested_tag or f"v{version}-build-{commit[:7] or 'local'}"
    return version, tag, commit


def write_checksum(archive):
    with archive.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    archive.with_name(archive.name + ".sha256").write_text(
        f"{digest}  {archive.name}\n", encoding="utf-8"
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--platform", choices=("windows", "linux"), required=True)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--tag", default="")
    parser.add_argument("--output", type=Path, default=Path("dist"))
    args = parser.parse_args()

    root = Path(__file__).resolve().parents[1]
    try:
        version, tag, commit = release_metadata(root, args.tag)
    except ValueError as error:
        parser.error(str(error))
    name = f"SawDraft-{tag}-{args.platform}-x86_64"
    executable = "sawdraft.exe" if args.platform == "windows" else "sawdraft"
    expected_magic = b"MZ" if args.platform == "windows" else b"\x7fELF"
    with args.binary.open("rb") as source:
        if source.read(len(expected_magic)) != expected_magic:
            parser.error(f"Binary is not a {args.platform} executable")

    args.output.mkdir(parents=True, exist_ok=True)
    suffix = ".zip" if args.platform == "windows" else ".tar.gz"
    archive = args.output / f"{name}{suffix}"
    with tempfile.TemporaryDirectory(prefix="sawdraft-package-") as staging:
        package = Path(staging) / name
        package.mkdir()
        shutil.copy2(args.binary, package / executable)
        if args.platform == "linux":
            (package / executable).chmod(0o755)
        shutil.copy2(root / "LICENSE", package / "LICENSE")
        shutil.copy2(root / "docs/releases/DOWNLOAD_README.md", package / "README.md")
        (package / "licenses").mkdir()
        shutil.copy2(
            root / "assets/fonts/LICENSE.txt",
            package / "licenses/LiberationSans-LICENSE.txt",
        )
        shutil.copytree(root / "examples", package / "examples")
        if args.platform == "windows":
            shutil.copy2(root / "docs/releases/WINDOWS_NOTICE.md", package / "WINDOWS_NOTICE.md")
        (package / "BUILD-INFO.txt").write_text(
            f"SawDraft {version}\nTag: {tag}\nCommit: {commit or 'local build'}\n"
            f"Platform: {args.platform} x86_64\n",
            encoding="utf-8",
        )
        if args.platform == "windows":
            with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as output:
                for path in sorted(package.rglob("*")):
                    if path.is_file():
                        output.write(path, path.relative_to(staging).as_posix())
        else:
            with tarfile.open(archive, "w:gz") as output:
                output.add(package, arcname=name)

    write_checksum(archive)
    print(archive)


if __name__ == "__main__":
    main()
