#!/usr/bin/env python3
"""Run isolated native fixture walkthroughs; captures and attempted-action traces.

A zero exit means the scripted actions and its explicit assertions completed. It
is not a claim that every rendered control was clicked or its pixels inspected.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
import json
import os
import signal
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
MODES = "cleanup cleanup-deep controls controls-json catalog files rooms construction bookcase crown plans cutting shopping selection appliance-fixes stacked-fixes replacement wall-ownership upper-settings room-creation architecture drawer-rails shopping-long plans-upper repeat-controls islands open-replace freezer-upper misc-elements vanity-add mirrors full-height responsive island-setup laundry assembly-previews diy-cleanup diy-recents".split()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", default="output/ui/repeat-audit")
    parser.add_argument("--modes", nargs="+", default=MODES)
    parser.add_argument("--widths", nargs="+", type=int, default=[1000, 1600])
    parser.add_argument("--jobs", type=int, default=3)
    parser.add_argument("--timeout", type=int, default=150)
    args = parser.parse_args()
    output = (ROOT / args.output).resolve()
    output.mkdir(parents=True, exist_ok=True)

    def run(mode, width):
        height = 700 if width == 1000 else 1000
        dest = output / str(width) / mode
        dest.mkdir(parents=True, exist_ok=True)
        env = os.environ.copy()
        env.pop("WAYLAND_DISPLAY", None)
        env.update(XDG_STATE_HOME=str(dest / "state"), LIBGL_ALWAYS_SOFTWARE="1")
        command = ["xvfb-run", "-a", "-s", f"-screen 0 {width}x{height}x24", str(ROOT / "target/debug/examples/layout_visual_audit"), str(width), str(height), str(dest), mode]
        started = time.monotonic()
        with (dest / "native.log").open("w") as log:
            process = subprocess.Popen(command,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
            try:
                status=process.wait(timeout=args.timeout)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid,signal.SIGTERM)
                try: process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(process.pid,signal.SIGKILL)
                    process.wait()
                status="timeout"
        text = (dest / "native.log").read_text()
        return dict(
            mode=mode,
            width=width,
            status=status,
            seconds=round(time.monotonic() - started, 1),
            captures=len(list(dest.glob("*.png"))),
            input_attempts=sum(line.startswith("INPUT\t") for line in text.splitlines()),
            received_clicks=sum(line.startswith("RECEIVED\t") for line in text.splitlines()),
            log=str(dest / "native.log"),
        )

    results = []
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        futures = [pool.submit(run, mode, width) for mode in args.modes for width in args.widths]
        for future in as_completed(futures):
            result = future.result()
            results.append(result)
            (output / "results.json").write_text(json.dumps(results, indent=2)+"\n")
            print(json.dumps(result), flush=True)
    raise SystemExit(int(any(result["status"] != 0 for result in results)))


if __name__ == "__main__":
    main()
