//! G1 experiment only. Fixed display bytes, no PTY or host event dispatch.
use alacritty_terminal::event::VoidListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::test::TermSize;
use alacritty_terminal::term::{Config, Osc52, TermDamage, TermMode};
use alacritty_terminal::vte::ansi::Processor;
use alacritty_terminal::Term;
use serde_json::{json, Value};

enum Step {
    Feed(&'static [u8]),
    Width(usize),
}

use Step::{Feed, Width};

// Cuts inside 界, a combining accent, bracketed paste, insert mode and both
// alternate-screen transitions. Every feed also causes a visible change.
const STEPS: &[(&str, Step)] = &[
    ("lead", Feed(b"hist\r\nbase\r\nfc\r\na\xe7")),
    ("wide", Feed(b"\x95\x8c\xcc")),
    ("wide_mark", Feed(b"\x81e\xcc")),
    ("accent", Feed(b"\x81X\x1b[?20")),
    ("paste", Feed(b"04h!\x1b[4")),
    ("insert", Feed(b"h\x1b[3;2H+\x1b[4l\x1b[?10")),
    ("enter", Feed(b"49h\x1b[2J\x1b[Halt\r\nn2\r\nn3")),
    ("alt_grow", Width(12)),
    ("scroll", Feed(b"\r\nn4\x1b[?104")),
    ("alt_shrink", Width(10)),
    ("return", Feed(b"9l")),
    ("grow", Width(12)),
    ("shrink", Width(10)),
    ("append", Feed(b"\r\nback\x1b[?2004l")),
];

fn terminal() -> Term<VoidListener> {
    let config = Config {
        scrolling_history: 12,
        osc52: Osc52::Disabled,
        ..Config::default()
    };
    Term::new(config, &TermSize::new(10, 3), VoidListener)
}

fn select_lines(t: &mut Term<VoidListener>) {
    let start = Point::new(t.topmost_line(), Column(0));
    let end = Point::new(t.bottommost_line(), t.last_column());
    let mut all = Selection::new(SelectionType::Lines, start, Side::Left);
    all.update(end, Side::Right);
    t.selection = Some(all);
}

fn snapshot(t: &mut Term<VoidListener>) -> Value {
    assert!(t.history_size() <= 12);
    let cursor = t.grid().cursor.point;
    let mut rows = Vec::new();
    for y in t.topmost_line().0..=t.bottommost_line().0 {
        let mut row: Vec<String> = Vec::new();
        for x in 0..t.columns() {
            let cell = &t.grid()[Point::new(Line(y), Column(x))];
            // The fixture has no literal spaces. VTE's one-column text query
            // returns empty for both padding and the second half of 界.
            let mut text = String::new();
            if cell.c != ' ' {
                text.push(cell.c);
            }
            text.extend(cell.zerowidth().unwrap_or_default());
            assert_eq!(
                cell.flags.contains(Flags::WIDE_CHAR),
                text.starts_with('界')
            );
            assert_eq!(
                cell.flags.contains(Flags::WIDE_CHAR_SPACER),
                row.last().is_some_and(|s| s.starts_with('界'))
            );
            row.push(text);
        }
        rows.push(row);
    }

    let prior = t.selection_to_string();
    select_lines(t);

    json!({
        "size": [t.columns(), t.screen_lines()],
        "cursor": [cursor.column.0, cursor.line.0],
        "history": t.history_size(),
        "cells": rows,
        "prior": prior,
        "all": t.selection_to_string().unwrap(),
    })
}

fn capture(reconcile: bool, mut feed: impl FnMut(&mut Term<VoidListener>, &[u8])) -> Vec<Value> {
    let mut t = terminal();
    let mut captures = Vec::new();
    for (name, step) in STEPS {
        // Each checkpoint leaves select-all active. In the adjusted run only,
        // invalidate changed selected text, and reacquire on a host width
        // change if the same full lines still select the identical string.
        let before = t.selection_to_string();
        let bytes = match step {
            Feed(bytes) => {
                feed(&mut t, bytes);
                *bytes
            }
            Width(cols) => {
                t.resize(TermSize::new(*cols, 3));
                &[][..]
            }
        };
        if reconcile {
            if matches!(step, Width(_)) {
                select_lines(&mut t);
            }
            if t.selection_to_string() != before {
                t.selection = None;
            }
        }
        let damage = match t.damage() {
            TermDamage::Full => json!("full"),
            TermDamage::Partial(lines) => {
                let ranges: Vec<_> = lines.map(|d| [d.line, d.left, d.right]).collect();
                assert!(!ranges.is_empty());
                json!(ranges)
            }
        };
        t.reset_damage();
        captures.push(json!({
            "step": name, "bytes": bytes,
            "alternate": t.mode().contains(TermMode::ALT_SCREEN),
            "paste": t.mode().contains(TermMode::BRACKETED_PASTE),
            "damage": damage,
            "state": snapshot(&mut t),
        }));
    }
    captures
}

fn bytewise(reconcile: bool) -> Vec<Value> {
    let mut parser: Processor = Processor::new();
    capture(reconcile, |t, bytes| {
        for b in bytes {
            parser.advance(t, &[*b]);
        }
    })
}

fn main() {
    let mut parser: Processor = Processor::new();
    let raw = capture(false, |t, bytes| parser.advance(t, bytes));
    println!(
        "{}",
        json!({
            "raw": raw, "bytewise": bytewise(false), "adjusted": bytewise(true)
        })
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn characterize_read_boundaries() {
        let mut parser: Processor = Processor::new();
        let expected = capture(false, |t, bytes| parser.advance(t, bytes));
        let len = expected
            .iter()
            .map(|s| s["bytes"].as_array().unwrap().len())
            .sum::<usize>();
        let alternate = bytewise(false);
        let mut differences = Vec::new();
        for cut in 0..=len {
            let mut parser: Processor = Processor::new();
            let mut offset = 0;
            let actual = capture(false, |t, bytes| {
                let split = cut.saturating_sub(offset).min(bytes.len());
                parser.advance(t, &bytes[..split]);
                parser.advance(t, &bytes[split..]);
                offset += bytes.len();
            });
            if actual != expected {
                assert!(actual == alternate, "third result at cut {cut}");
                differences.push(cut);
            }
        }
        assert_eq!(differences, [22, 23]);
    }

    #[test]
    fn clean_utf8_can_lose_an_ascii_cell() {
        use alacritty_terminal::vte::{Parser, Perform};

        struct Printed(String);
        impl Perform for Printed {
            fn print(&mut self, c: char) {
                self.0.push(c);
            }
        }

        let read = |parts: &[&[u8]]| {
            let mut raw = Parser::new();
            let mut printed = Printed(String::new());
            let mut term = terminal();
            let mut parser: Processor = Processor::new();
            assert_eq!(parts.concat(), "éeé".as_bytes());
            for bytes in parts {
                parser.advance(&mut term, bytes);
                raw.advance(&mut printed, bytes);
            }
            let cells = term.bounds_to_string(
                Point::new(Line(0), Column(0)),
                Point::new(Line(0), Column(2)),
            );
            assert_eq!(printed.0, cells);
            cells
        };
        // Every partition of the five bytes into nonempty reads.
        let bytes = "éeé".as_bytes();
        let mut dropped = Vec::new();
        for mask in 0..16 {
            let mut parts = Vec::new();
            let mut start = 0;
            for i in 1..=bytes.len() {
                if i == bytes.len() || mask & (1 << (i - 1)) != 0 {
                    parts.push(&bytes[start..i]);
                    start = i;
                }
            }
            match read(&parts).as_str() {
                "éeé" => {}
                "éé" => dropped.push(mask),
                _ => panic!("unexpected text at mask {mask}"),
            }
        }
        assert_eq!(dropped, [1, 9]);
    }

    #[test]
    fn same_view_does_not_identify_paste_mode_or_history() {
        let inspect = |bytes: &[u8]| {
            let mut term = terminal();
            let mut parser: Processor = Processor::new();
            parser.advance(&mut term, bytes);
            (snapshot(&mut term), *term.mode())
        };
        let (a, normal) = inspect(b"a\r\n1\r\n2\r\n3");
        let (b, _) = inspect(b"b\r\n1\r\n2\r\n3");
        let (c, paste) = inspect(b"a\r\n1\r\n2\r\n3\x1b[?2004h");
        assert_eq!(a, c);
        assert_eq!(a["cursor"], b["cursor"]);
        assert_eq!(
            a["cells"].as_array().unwrap()[1..],
            b["cells"].as_array().unwrap()[1..]
        );
        assert_ne!(a["all"], b["all"]);
        assert_eq!(normal ^ paste, TermMode::BRACKETED_PASTE);
    }

    #[test]
    fn raw_damage_misses_a_combining_mark_even_without_selection() {
        for (base, width) in [("e", 1), ("界", 2)] {
            let mut term = terminal();
            let mut parser: Processor = Processor::new();
            parser.advance(&mut term, base.as_bytes());
            assert!(matches!(term.damage(), TermDamage::Full));
            term.reset_damage();
            parser.advance(&mut term, "\u{301}".as_bytes());
            let anchor = Point::new(Line(0), Column(0));
            assert_eq!(term.grid()[anchor].zerowidth(), Some(&['\u{301}'][..]));
            let TermDamage::Partial(mut lines) = term.damage() else {
                panic!("recheck damage policy on engine update")
            };
            let line = lines.next().unwrap();
            assert!(lines.next().is_none());
            assert_eq!((line.line, line.left, line.right), (0, width, width));
            assert_eq!(line.left.saturating_sub(2), 0);
        }
    }

    #[test]
    fn style_and_cursor_are_queryable_without_pixels() {
        use alacritty_terminal::vte::ansi::{Color, Rgb};
        let mut term = terminal();
        let mut parser: Processor = Processor::new();
        parser.advance(&mut term, b"\x1b[?25l\x1b[1;38;2;11;22;33mA\x1b[0mB");
        assert!(!term.mode().contains(TermMode::SHOW_CURSOR));
        let a = &term.grid()[Point::new(Line(0), Column(0))];
        let b = &term.grid()[Point::new(Line(0), Column(1))];
        assert!(a.flags.contains(Flags::BOLD) && !b.flags.contains(Flags::BOLD));
        assert_eq!(
            a.fg,
            Color::Spec(Rgb {
                r: 11,
                g: 22,
                b: 33
            })
        );
        assert_ne!(a.fg, b.fg);
        parser.advance(&mut term, b"\x1b[?25h");
        assert!(term.mode().contains(TermMode::SHOW_CURSOR));
    }
}
