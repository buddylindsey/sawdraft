#!/usr/bin/env python3
"""Read-only SawDraft build preflight. Does not install tools or remove caches."""
import argparse
import ctypes
import os
from pathlib import Path
import shutil
import subprocess
import sys


def check_environment(native=False):
    problems = []
    commands = ['git', 'cargo', 'make'] + (['Xvfb', 'xwininfo', 'xdotool'] if native else [])
    missing = [command for command in commands if not shutil.which(command)]
    for command in missing:
        problems.append(f'Missing command: {command}. Install it before starting workers.')
    if 'cargo' not in missing:
        for component in ('fmt', 'clippy'):
            command = ['cargo', component, '--version']
            try:
                result = subprocess.run(command, text=True, stdout=subprocess.PIPE,
                                        stderr=subprocess.STDOUT, timeout=10)
                if result.returncode:
                    problems.append(f'{" ".join(command)} failed: {result.stdout.strip()[:300]}. '
                                    'Install or repair the active toolchain rustfmt/Clippy components.')
                else:
                    print(result.stdout.strip())
            except (OSError, subprocess.TimeoutExpired) as error:
                problems.append(f'{" ".join(command)} could not run: {error}')
    paths = [Path.cwd(), Path(os.environ.get('CARGO_TARGET_DIR', 'target')).resolve()]
    for path in dict.fromkeys(paths):
        existing = path
        while not existing.exists():
            existing = existing.parent
        free_gib = shutil.disk_usage(existing).free / (1024 ** 3)
        print(f'{path}: {free_gib:.1f} GiB free')
        if free_gib < 2:
            problems.append(f'Less than 2 GiB free for {path}. Free space before starting workers; no files were removed.')
        elif free_gib < 10:
            print('Warning: less than 10 GiB free; a fresh build may need more space.')
    for name in ('CARGO_TARGET_DIR', 'CARGO_BUILD_JOBS', 'CARGO_PROFILE_DEV_DEBUG',
                 'CARGO_PROFILE_TEST_DEBUG', 'CARGO_INCREMENTAL'):
        print(f'{name}={os.environ.get(name, "(default)")}')
    if native:
        if not sys.platform.startswith('linux'):
            problems.append('--native checks the Linux X11 route; use the platform-specific walkthrough instead.')
        else:
            for library in ('libX11.so.6', 'libxkbcommon-x11.so.0'):
                try:
                    ctypes.CDLL(library)
                except OSError:
                    problems.append(f'Missing/load failure: {library}. Install the native runtime dependency.')
        print('Native probe covers Xvfb tools and X11 libraries, not desktop interaction or container permissions.')
    for problem in problems:
        print('ERROR: ' + problem)
    return 1 if problems else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--native', action='store_true', help='also check the Linux Xvfb testing tools/runtime')
    args = parser.parse_args()
    return check_environment(args.native)


if __name__ == '__main__':
    sys.exit(main())
