//! GTK4/VTE reference adapter. Real PTY and native widget; not the
//! finished Gibson World compositor or cooperative attachment implementation.

use std::cell::Cell;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;
use std::rc::Rc;
use std::time::Duration;

use gibby::cli::shell_path;
use gibby::graphics::{brand_plane, packed_rgb};
use vte4::gtk::{self, gdk, gio, glib, pango};
use vte4::gtk::prelude::*;
use vte4::prelude::{TerminalExt, TerminalExtManual};

pub fn run(smoke: bool) -> Result<i32, String> {
    gtk::init().map_err(|e| format!("cannot open graphical display: {e}"))?;

    let command = if smoke {
        vec![
            "/bin/sh".to_owned(),
            "-c".to_owned(),
            "test -t 0 && test -t 1 || exit 24; printf 'GIBBY_PTY_SMOKE\\n'; exit 23".to_owned(),
        ]
    } else {
        vec![shell_path(std::env::var("SHELL").ok().as_deref())?]
    };
    let argv: Vec<&str> = command.iter().map(String::as_str).collect();
    let terminal = vte4::Terminal::new();
    terminal.set_scrollback_lines(10_000);
    terminal.set_font(Some(&pango::FontDescription::from_string("Monospace 12")));
    let fg = gdk::RGBA::parse("#f0edf8").map_err(|e| e.to_string())?;
    let bg = gdk::RGBA::parse("#10131b").map_err(|e| e.to_string())?;
    terminal.set_colors(Some(&fg), Some(&bg), &[]);
    terminal.set_hexpand(true);
    terminal.set_vexpand(true);

    // Direct RGB transfer from the actual pinned LibGibson crate to a native
    // texture, without an ANSI or terminal-cell conversion.
    let plane = brand_plane();
    let bytes = glib::Bytes::from_owned(packed_rgb(&plane));
    let texture = gdk::MemoryTexture::new(
        i32::from(plane.width()),
        i32::from(plane.height()),
        gdk::MemoryFormat::R8g8b8,
        &bytes,
        usize::from(plane.width()) * 3,
    );
    let mark = gtk::Picture::for_paintable(&texture);
    mark.set_size_request(48, 32);
    mark.set_can_shrink(true);
    let header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    header.append(&mark);
    header.append(&gtk::Label::new(Some("gibby  /  powered by Gibson")));
    let scroll = gtk::ScrolledWindow::new();
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroll.set_child(Some(&terminal));
    scroll.set_vexpand(true);
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.append(&header);
    root.append(&scroll);
    let window = gtk::Window::builder()
        .title("Gibby — Rust reference terminal")
        .default_width(1000)
        .default_height(650)
        .child(&root)
        .build();

    // Scope shortcuts to the terminal surface; leave Ctrl+C to the child.
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak_terminal = terminal.downgrade();
    keys.connect_key_pressed(move |_, key, _, modifiers| {
        let required = gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::SHIFT_MASK;
        if !modifiers.contains(required) {
            return glib::Propagation::Proceed;
        }
        let Some(t) = weak_terminal.upgrade() else {
            return glib::Propagation::Proceed;
        };
        match key.to_unicode().map(|c| c.to_ascii_lowercase()) {
            Some('c') => t.copy_clipboard_format(vte4::Format::Text),
            Some('v') => t.paste_clipboard(),
            Some('+' | '=') => t.set_font_scale((t.font_scale() + 0.1).min(3.0)),
            Some('-' | '_') => t.set_font_scale((t.font_scale() - 0.1).max(0.6)),
            Some('0' | ')') => t.set_font_scale(1.0),
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    });
    terminal.add_controller(keys);

    let event_loop = glib::MainLoop::new(None, false);
    let result = Rc::new(Cell::new(if smoke { 1 } else { 0 }));
    let cancellation = gio::Cancellable::new();

    let loop_on_exit = event_loop.clone();
    let result_on_exit = result.clone();
    terminal.connect_child_exited(move |_, raw| {
        let status = ExitStatus::from_raw(raw);
        let code = status.code().unwrap_or_else(|| 128 + status.signal().unwrap_or(1));
        if smoke {
            println!("PTY child exit={code}; expected=23");
            result_on_exit.set(if code == 23 { 0 } else { 1 });
        } else {
            result_on_exit.set(code);
        }
        loop_on_exit.quit();
    });

    let loop_on_close = event_loop.clone();
    let cancel_on_close = cancellation.clone();
    window.connect_close_request(move |_| {
        cancel_on_close.cancel();
        loop_on_close.quit();
        glib::Propagation::Proceed
    });

    window.present();
    terminal.grab_focus();
    let loop_on_error = event_loop.clone();
    let result_on_error = result.clone();
    terminal.spawn_async(
        vte4::PtyFlags::DEFAULT,
        None,
        &argv,
        &[],
        glib::SpawnFlags::empty(),
        || {},
        10_000,
        Some(&cancellation),
        move |spawn| {
            if let Err(e) = spawn {
                eprintln!("VTE spawn failed: {e}");
                result_on_error.set(1);
                loop_on_error.quit();
            }
        },
    );
    if smoke {
        let loop_on_timeout = event_loop.clone();
        let result_on_timeout = result.clone();
        let cancel_on_timeout = cancellation.clone();
        glib::timeout_add_local_once(Duration::from_secs(15), move || {
            eprintln!("Gibby PTY smoke timed out");
            result_on_timeout.set(1);
            cancel_on_timeout.cancel();
            loop_on_timeout.quit();
        });
    }
    event_loop.run();
    window.close();
    Ok(result.get())
}
