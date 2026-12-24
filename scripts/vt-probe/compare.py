"""Replay the synthetic Rust fixture against GTK4/VTE on a private Xvfb."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


def launch():
    # Never select terminal text on an operator's display. No PTY or shell.
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify-receipt", action="store_true",
                        help="require the exact known discrepancies and the adjusted replay")
    args = parser.parse_args()
    env = dict(os.environ, GDK_BACKEND="x11", GSK_RENDERER="cairo",
               GTK_A11Y="none", GSETTINGS_BACKEND="memory")
    for key in ("DISPLAY", "WAYLAND_DISPLAY", "DBUS_SESSION_BUS_ADDRESS"):
        env.pop(key, None)
    # Import this file only in the private child. The CLI always launches Xvfb.
    child = ("import runpy,sys; "
             "sys.exit(runpy.run_path(sys.argv[1])['compare'](sys.argv[2] == 'True'))")
    command = ["xvfb-run", "-a", "-s", "-nolisten tcp -screen 0 800x600x24",
               sys.executable, "-I", "-B", "-c", child, __file__, str(args.verify_receipt)]
    return subprocess.run(command, env=env, timeout=60, check=False).returncode


def apply_step(t, glib, step, width):
    data = bytes(step["bytes"])
    if not data:
        t.set_size(width, 3)
        return

    # Use a content notification instead of a fixed sleep. A timeout, a stale
    # snapshot or an unexpected selection transition must fail the comparison.
    loop = glib.MainLoop()
    changed = False

    def notify(_):
        nonlocal changed
        changed = True
        loop.quit()

    handler = t.connect("contents-changed", notify)
    timeout = glib.timeout_add(2000, loop.quit)
    try:
        t.feed(data)
        if not changed:
            loop.run()
        if not changed:
            raise TimeoutError(step["step"])
        glib.source_remove(timeout)
    finally:
        t.disconnect(handler)


def snapshot(t, fmt):
    width, height = t.get_column_count(), t.get_row_count()
    assert width in (10, 12) and height == 3
    # VTE cursor and range calls use absolute rows. All fixture rows start
    # with ink, even the oldest history row. Locate them without reading any
    # candidate coordinates. Blank rows need a different oracle.
    def read(y, x):
        return t.get_text_range_format(fmt, y, x, y, x + 1)[0]

    ink = [y for y in range(32) if read(y, 0)]
    assert ink and ink == list(range(min(ink), max(ink) + 1))
    adj = t.get_vadjustment()
    history = len(ink) - height
    assert 0 <= history <= 12 and adj.get_value() == history
    assert adj.get_page_size() == height and adj.get_upper() == len(ink)
    x, y = t.get_cursor_position()
    prior = t.get_text_selected(fmt) if t.get_has_selection() else None
    t.select_all()
    assert t.get_has_selection()
    return {
        "size": [width, height],
        "cursor": [x, y - ink[0] - history],
        "history": history,
        "cells": [[read(row, col) for col in range(width)] for row in ink],
        "prior": prior,
        "all": t.get_text_selected(fmt),
    }, ink[0]


# Independent line and cursor sentinels. No wrapping or literal space bytes.
PRIMARY = "hist\nbase\nfc\na+界\u0301e\u0301X!"
ALT, SCROLLED = "alt\nn2\nn3", "n2\nn3\nn4"
GOLDEN = {
    "lead": (1, "hist\nbase\nfc\na"),
    "wide": (3, "hist\nbase\nfc\na界"),
    "wide_mark": (4, "hist\nbase\nfc\na界\u0301e"),
    "accent": (5, "hist\nbase\nfc\na界\u0301e\u0301X"),
    "paste": (6, "hist\nbase\nfc\na界\u0301e\u0301X!"),
    "insert": (2, PRIMARY),
    "enter": (2, ALT),
    "alt_grow": (2, ALT),
    "scroll": (2, SCROLLED),
    "alt_shrink": (2, SCROLLED),
    "return": (2, PRIMARY),
    "grow": (2, PRIMARY),
    "shrink": (2, PRIMARY),
    "append": (4, PRIMARY + "\nback"),
}


def missed(previous, step, left_pad):
    """Visible text changes left stale by the supplied inclusive damage bounds."""
    damage = step["damage"]
    if damage == "full":
        return []
    state = step["state"]
    width, height = state["size"]
    assert previous and previous["size"] == state["size"]
    assert all(0 <= y < height and 0 <= a <= b < width for y, a, b in damage)
    old = previous["cells"][-height:]
    new = state["cells"][-height:]
    return [(step["step"], x, y)
            for y in range(height) for x in range(width)
            if old[y][x] != new[y][x]
            and not any(r == y and a - left_pad <= x <= b for r, a, b in damage)]


def compare(verify_receipt):
    import gi
    gi.require_version("Gtk", "4.0")
    gi.require_version("Vte", "3.91")
    from gi.repository import GLib, Gtk, Vte
    Gtk.init()
    w, t = Gtk.Window(), Vte.Terminal()
    w.set_child(t)
    w.realize()
    t.realize()
    t.set_scrollback_lines(12)
    t.set_size(10, 3)
    trace = json.loads(subprocess.check_output(
        ["cargo", "run", "--quiet", "--offline", "--locked"],
        cwd=Path(__file__).parent, timeout=30))
    print("GTK", Gtk.get_major_version(), Gtk.get_minor_version(), Gtk.get_micro_version(),
          "VTE", Vte.get_major_version(), Vte.get_minor_version(), Vte.get_micro_version())
    selection, lost, stale = [], [], []
    previous = raw_previous = None
    raw_diffs, raw_stale = [], []
    raw_hash = hashlib.sha256(json.dumps(trace["raw"], sort_keys=True).encode()).hexdigest()
    try:
        streams = zip(GOLDEN, trace["raw"], trace["bytewise"], trace["adjusted"], strict=True)
        for name, raw, single, adjusted in streams:
            assert name == raw["step"] == single["step"] == adjusted["step"]
            assert raw["bytes"] == single["bytes"] == adjusted["bytes"]
            width = 12 if name in ("alt_grow", "scroll", "grow") else 10
            resize = name in ("alt_grow", "alt_shrink", "grow", "shrink")
            assert resize == (not raw["bytes"]) and len(raw["bytes"]) <= 64
            apply_step(t, GLib, raw, width)
            ref, origin = snapshot(t, Vte.Format.TEXT)
            x, lines = GOLDEN[name]
            assert ref["size"] == [width, 3] and ref["cursor"] == [x, 2], name
            assert ref["all"] == lines + "\n", name
            assert ["".join(r) for r in ref["cells"]] == lines.split("\n"), name
            prior = (lines + "\n" if resize else
                     PRIMARY + "\n" if name == "append" else None)
            assert ref["prior"] == prior, name
            for run in (raw, single, adjusted):
                assert run["alternate"] == (lines in (ALT, SCROLLED)), name
                assert run["paste"] == (name not in ("lead", "wide", "wide_mark", "accent", "append")), name
            assert adjusted["state"] == ref, (name, "adjusted", adjusted["state"], ref)
            if raw["state"] != ref:
                raw_diffs.append(name)
            raw_stale.extend(missed(raw_previous, raw, 0))
            raw_previous = raw["state"]
            if raw["state"] != single["state"]:
                lost.append(name)
            for key, expected in ref.items():
                actual = single["state"][key]
                if actual != expected:
                    selection.append((name, key, actual))
            stale.extend(missed(previous, single, 0))
            assert not missed(previous, adjusted, 2), name
            previous = ref
            print(json.dumps({"step": name, "first_row": origin, "vte": ref},
                             ensure_ascii=False))
    finally:
        w.destroy()

    print("Raw trace SHA-256", raw_hash)
    print("Raw mismatches", raw_diffs, "Uncovered cells", raw_stale)
    print("Chunk-sensitive states", lost)
    print("Bytewise differences", selection, "Uncovered cells", stale)
    if not verify_receipt:
        return 3 if raw_diffs or raw_stale else 0

    # Exact regression expectations. Any new difference OR disappearance of
    # an old difference requires inspection. Never count this as raw parity.
    assert raw_hash == "03d5ca83f75b197a38cd558a81cfa9482cfd4b86e3c88b13710ba0bfcf7c0a10"
    assert raw_stale == [("wide_mark", 1, 2), ("accent", 1, 2)]
    assert raw_diffs == [name for name in GOLDEN if name not in ("lead", "enter")]
    expected = [(name, "prior", GOLDEN[name][1] + "\n")
                for name in ("wide", "wide_mark", "accent", "paste", "insert")]
    expected.extend([("alt_grow", "prior", None), ("scroll", "prior", "n2\nn3\n"),
                     ("alt_shrink", "prior", None), ("grow", "prior", None),
                     ("shrink", "prior", None)])
    assert lost == ["wide_mark", "accent", "paste", "insert", "return", "grow", "shrink", "append"]
    assert selection == expected and stale == [("wide_mark", 1, 2), ("accent", 3, 2)]
    print("Recorded differences reproduced. Adjusted fixture matched all 14 checkpoints.")
    return 0


if __name__ == "__main__":
    sys.exit(launch())
