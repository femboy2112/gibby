"""Minimal real GTK3/VTE host. No LibGibson native compositor is linked yet."""

import argparse
import os
import pwd
import sys

from . import __version__


def shell_argv() -> list[str]:
    shell = os.environ.get("SHELL") or pwd.getpwuid(os.getuid()).pw_shell or "/bin/sh"
    if not os.path.isabs(shell) or not os.access(shell, os.X_OK) or not os.path.isfile(shell):
        raise ValueError("configured shell must be an executable absolute path")
    return [shell]


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="Gibby — GTK/VTE reference host (bootstrap)")
    parser.add_argument("--version", action="version", version=__version__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--probe", action="store_true", help="check installed GTK/VTE bindings")
    mode.add_argument("--smoke", action="store_true", help="spawn a known child and check its exit")
    args = parser.parse_args(argv)
    try:
        import gi
        gi.require_version("Gtk", "3.0")
        gi.require_version("Vte", "2.91")
        from gi.repository import Gdk, GLib, Gtk, Pango, Vte
    except (ImportError, ValueError) as exc:
        print(f"Gibby needs system Python with GTK3/VTE 2.91: {exc}", file=sys.stderr)
        return 2

    if args.probe:
        print(f"Gibby {__version__}: GTK {Gtk.get_major_version()}.{Gtk.get_minor_version()}, "
              f"VTE {Vte.get_major_version()}.{Vte.get_minor_version()}; native Gibson integration absent")
        return 0

    if not Gtk.init_check([])[0]:
        print("Gibby requires a graphical display for the VTE reference host.", file=sys.stderr)
        return 2

    try:
        command = ["/bin/sh", "-c", "printf 'GIBBY_PTY_SMOKE\\n'; exit 23"] if args.smoke else shell_argv()
    except (ValueError, KeyError) as exc:
        print(f"Gibby: {exc}", file=sys.stderr)
        return 2

    window = Gtk.Window(title="Gibby — reference terminal")
    window.set_default_size(1000, 650)
    terminal = Vte.Terminal()
    terminal.set_scrollback_lines(10000)
    terminal.set_font(Pango.FontDescription.from_string("Monospace 12"))
    foreground, background = Gdk.RGBA(), Gdk.RGBA()
    foreground.parse("#f0edf8")
    background.parse("#10131b")
    terminal.set_color_foreground(foreground)
    terminal.set_color_background(background)
    scroll = Gtk.ScrolledWindow()
    scroll.set_policy(Gtk.PolicyType.NEVER, Gtk.PolicyType.AUTOMATIC)
    scroll.add(terminal)
    window.add(scroll)
    result = 1 if args.smoke else 0

    def on_key(_widget, event):
        required = Gdk.ModifierType.CONTROL_MASK | Gdk.ModifierType.SHIFT_MASK
        if event.state & required != required:
            return False
        key = Gdk.keyval_name(event.keyval).lower()
        if key == "c":
            terminal.copy_clipboard_format(Vte.Format.TEXT)
        elif key == "v":
            terminal.paste_clipboard()
        elif key in ("plus", "equal"):
            terminal.set_font_scale(min(3.0, terminal.get_font_scale() + 0.1))
        elif key in ("minus", "underscore"):
            terminal.set_font_scale(max(0.6, terminal.get_font_scale() - 0.1))
        elif key in ("0", "parenright"):
            terminal.set_font_scale(1.0)
        else:
            return False
        return True

    def on_exit(_widget, status):
        nonlocal result
        code = os.waitstatus_to_exitcode(status)
        if args.smoke:
            result = 0 if code == 23 else 1
            print(f"PTY child exit={code}; expected=23")
        else:
            result = code if code >= 0 else 128 - code
        window.destroy()

    def on_timeout():
        print("Gibby PTY smoke timed out", file=sys.stderr)
        window.destroy()
        return False

    terminal.connect("key-press-event", on_key)
    terminal.connect("child-exited", on_exit)
    window.connect("destroy", lambda *_: Gtk.main_quit())
    window.show_all()
    terminal.grab_focus()

    # G0 pilot: synchronous spawn for the smallest stable GI surface.
    # Replace with cancellable asynchronous launch during production qualification.
    try:
        ok, _pid = terminal.spawn_sync(
            Vte.PtyFlags.DEFAULT, os.getcwd(), command, None,
            GLib.SpawnFlags.DEFAULT, None, None, None,
        )
        if not ok:
            print("VTE could not spawn the shell", file=sys.stderr)
            window.destroy()
            return 1
    except (GLib.Error, TypeError) as exc:
        print(f"VTE shell launch failed: {exc}", file=sys.stderr)
        window.destroy()
        return 1
    if args.smoke:
        GLib.timeout_add_seconds(10, on_timeout)
    Gtk.main()
    return result
