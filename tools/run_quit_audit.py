#!/usr/bin/env python3
"""Native Linux/X11 Quit audit. Send WM_DELETE_WINDOW, never synthetic egui Close.

Requires a working DISPLAY. Captures belong to the native example, and fixture
preferences/files remain beneath the specified output directory. This does not
validate a window manager's titlebar or native file chooser.
"""
import argparse
import ctypes as C
import os
from pathlib import Path
import re
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]


class ClientMessage(C.Structure):
    _fields_ = [("type", C.c_int), ("serial", C.c_ulong), ("send_event", C.c_int),
                ("display", C.c_void_p), ("window", C.c_ulong),
                ("message_type", C.c_ulong), ("format", C.c_int),
                ("data", C.c_long * 5)]


class XEvent(C.Union):
    _fields_ = [("client", ClientMessage), ("pad", C.c_long * 24)]


def close_window():
    info = subprocess.check_output(["xwininfo", "-name", "SawDraft Quit audit"], text=True)
    window = int(re.search(r"Window id: (0x[0-9a-f]+)", info)[1], 16)
    x11 = C.CDLL("libX11.so.6")
    x11.XOpenDisplay.argtypes = [C.c_char_p]
    x11.XOpenDisplay.restype = C.c_void_p
    x11.XInternAtom.argtypes = [C.c_void_p, C.c_char_p, C.c_int]
    x11.XInternAtom.restype = C.c_ulong
    x11.XSendEvent.argtypes = [C.c_void_p, C.c_ulong, C.c_int, C.c_long, C.POINTER(XEvent)]
    x11.XFlush.argtypes = [C.c_void_p]
    x11.XCloseDisplay.argtypes = [C.c_void_p]
    display = x11.XOpenDisplay(None)
    if not display:
        raise RuntimeError("Cannot open native display")
    try:
        event = XEvent()
        event.client.type = 33  # ClientMessage
        event.client.display = display
        event.client.window = window
        event.client.message_type = x11.XInternAtom(display, b"WM_PROTOCOLS", 0)
        event.client.format = 32
        event.client.data[0] = x11.XInternAtom(display, b"WM_DELETE_WINDOW", 0)
        if not x11.XSendEvent(display, window, 0, 0, C.byref(event)):
            raise RuntimeError("Window close delivery failed")
        x11.XFlush(display)
    finally:
        x11.XCloseDisplay(display)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", default="output/quit-audit")
    args = parser.parse_args()
    for width, height in [(1000, 700), (1600, 1000)]:
        for host in ["desktop", "direct"]:
            for mode in ["normal", "held", "invalid", "retry", "rescue", "untitled"]:
                dest = (ROOT / args.output / str(width) / host / mode).resolve()
                dest.mkdir(parents=True, exist_ok=True)
                request = dest / "close-request"
                request.unlink(missing_ok=True)
                env = os.environ.copy()
                env.pop("WAYLAND_DISPLAY", None)
                env.update(XDG_STATE_HOME=str(dest / "state"), XDG_CONFIG_HOME=str(dest / "config"),
                           LIBGL_ALWAYS_SOFTWARE="1")
                command = [str(ROOT / "target/debug/examples/quit_audit"), str(width), str(height), str(dest), mode, host]
                with (dest / "native.log").open("w") as log:
                    process = subprocess.Popen(command, env=env, stdout=log, stderr=subprocess.STDOUT)
                    end = time.monotonic() + 40
                    sent = 0
                    try:
                        while process.poll() is None:
                            if time.monotonic() > end:
                                raise RuntimeError(f"Timed out: {dest}")
                            if request.exists():
                                value = request.read_text()
                                if value and int(value) > sent:
                                    close_window()
                                    sent = int(value)
                            time.sleep(0.02)
                        if process.returncode:
                            raise RuntimeError(f"Failed: {dest / 'native.log'}")
                    finally:
                        if process.poll() is None:
                            process.terminate()
                            process.wait(timeout=5)
                print(f"PASS {width}x{height} {host} {mode}: {sent} native close requests", flush=True)


if __name__ == "__main__":
    main()
