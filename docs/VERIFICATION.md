# Verification ledger

## Historical Python reference — observed

Exact commit 7ef1393dcb6ae2093f8c5197914f0646507a1da8, [GitHub Actions 47226765089](https://github.com/femboy2112/gibby/actions/runs/47226765089): 13 headless tests passed; GTK 3.24/VTE 0.76 probe; Xvfb real PTY child exit=23 expected=23. Archived under reference/python, not evidence for Rust.

## Rust bootstrap — observed at exact historical head

Commit d14db497d8b15e191698a75eeea941ef6a26e429, [GitHub Actions 47227909979](https://github.com/femboy2112/gibby/actions/runs/47227909979): both rust-headless and rust-vte-smoke jobs completed successfully. Inspected job step conclusions: Rust 1.85.0 no-default-features tests and probe, SVG XML parse, desktop build, probe, GSK_RENDERER=cairo real-PTY smoke under Xvfb all succeeded. This is hosted-CI evidence of the bootstrap, not independently rerun here and not native full-window or physical display evidence. Actual LibGibson v0.9.2 pin dd1bac021db19b5e5077b395a59d3be17f958ce9. Cargo.lock still absent at the baseline. Rust 1.85 is qualified only for that bootstrap run, not a stable release contract.

## Owner-approved product contract (2026-12-04)

[1.0 specification](GIBBY_1_0_SPEC.md) and supporting docs reconcile the full-window channel model, Gibson-owned terminal glyph rendering, professional cinematic style, real Bash with sane optional shell integration, and resolution independence. No Rust runtime or dependency changes in this documentation/branding revision. No new implementation/1.0 claims.

Brand SVG: locally rendered the revised vector at 740 and 320 px widths with Inkscape/DejaVu Sans; XML parsed. Inkscape reported wordmark bbox x=127.055..324.434, y=34.3359..100.6757; byline x=130.981..287.554, y=111.578..119.14148; manifesto x=71.6899..328.0849, y=159.962..176.0001; tagline x=110.685..289.162, y=193.867..205.2122, all within 400 × 235 viewBox. Wordmark descenders do not overlap byline; rendered 740 px preview visually checked. Font fallback across all platforms remains unqualified; source is editable SVG. Prior artwork retained in Git history.

Open gates: native LibGibson compositor, semantic VT access and Gibson-owned glyph renderer, native application SDK, authenticated IPC, full-window switching/return, actual shell and layout preservation, physical X11/Wayland/MATE, terminal interoperability, accessibility, memory/latency, hostile-input security, daily-driver UX, packaging, dependency/license audit and owner live acceptance. Use the exact release matrix in section 11 of the spec. Do not treat docs or a headless screenshot as runtime evidence.

## Release automation — candidate (2026-12-04)

Specification/branding commit f0b916aa10ab657df9605997124d011d2cc20293: [CI 47289380370](https://github.com/femboy2112/gibby/actions/runs/47289380370) completed successfully. Release contract, Broadcast Standard, preparation tooling, unit fixtures and trusted-main publish workflow added in the next revision. No public release claim; 0.0.0 remains sentinel and license/distribution hold is active. Rust release tooling and publication path require exact-head CI and a real qualified locked candidate; connector authoring environment has no cargo/network access to execute a build. Do not count a skipped publisher as a publication test.

## G2 experiment · selected window and geometry

[Specification §4](GIBBY_1_0_SPEC.md#4-channel-model--like-a-television-changing-channels) · [Test fixture](../src/window_selection_probe.rs)

**REFUTED.** Per-origin lease acceptance alone cannot determine which native channel owns the drawable area. With two active origins each `Slot` accepts its own frame. Selection plus lease equality also fails when the operator switches A → B → A and an old A event arrives. Matching geometry alone misses resize and scale round trips.

**OBSERVED.** On branch `research/g2-window-selection-probe`, the baseline `2a6d95490c036e25a5375d87d4df1dcb99126440` passed ten standalone slot tests. The test-only model in `3b7a173e5ccddd634d6d2ff5d7e804f5f856e0f4` and `d4d92bea6ab1b094a562c0a412b45cdcb428f531` passed all fifteen at the latter revision on Linux with rustc 1.85.1. It uses the existing Rust slot and lease checks. The model stores one selected origin per window and stamps pending work with a checked mapping generation. Returning to the terminal hides a native channel while preserving its attachment. A delayed disconnect for an older lease cannot dismiss a replacement.

~~~sh
mkdir -p local-evidence
rustc --edition 2021 -D warnings --test src/attachment.rs -o local-evidence/window-probe
local-evidence/window-probe --test-threads 1
rustfmt --edition 2021 --check src/window_selection_probe.rs
~~~

Five independent edits to temporary copies each compiled and then failed assertions under the same standalone test command.

| Mutation | Failing tests |
| --- | ---: |
| Ignore selected view and use the slot alone | 4 |
| Stamp every view with generation zero | 3 |
| Include the pixel at x = width | 1 |
| Skip the live slot check at dispatch | 1 |
| Wrap the mapping counter at exhaustion | 1 |

**UNVERIFIED.** This is a synthetic host-state experiment with trusted serialized transitions. It creates no window, peer, PTY, input queue or renderer. No runtime path adopts this policy. The probe covers half-open pointer coordinates at 2003 × 1127, resize and scale changes. It supplies no physical pixel evidence. The locked offline Cargo baseline could not fetch the uncached pinned renderer. The baseline has no committed lockfile. Workspace formatting reports existing differences in attachment and desktop source, unchanged by this probe. The new test file passes rustfmt.

Next compare these transitions with a real two-pane host. Queue a frame and captured pointer before a resize, switch away and return, then drain both and require rejection. Check protected recovery and actual shell, scrollback, focus and workspace preservation on the same native window. Keep those gates open until the host exists.

## G1 experiment · terminal state before glyph rendering

**REFUTED.** A direct feed of arbitrary read boundaries into this
candidate does not preserve even valid UTF-8 on the probe below.
**OBSERVED.** Its grid, history, modes, selection and damage are
accessible. A bounded test adjustment matched all 14 reference snapshots.
Keep the engine choice open.

Base `80450f177a456546eb4f09a58b5b40ed40b24d8b`, probe
`2ad3fd68dff9074ef712f48cd3100d0d6a0c63cc`. This is a separate
[test crate](../scripts/vt-probe/src/main.rs) with its own lockfile.
The application, its LibGibson v0.9.2 pin and the release policy are unchanged.
See [roadmap G1](../ROADMAP.md) and [specification §3](GIBBY_1_0_SPEC.md#3-terminal-equivalence-and-10-shell-scope).

### What could a host observe?

* [Alacritty Terminal 0.26.0](https://docs.rs/alacritty_terminal/0.26.0/alacritty_terminal/term/struct.Term.html)
  exposes `grid`, `mode`, `selection_to_string`, `resize` and `damage`.
  The probe also checks wide continuation flags, combining marks,
  cursor visibility, bold and RGB. The parser is Rust
  [vte 0.15.0](https://docs.rs/vte/0.15.0/vte/struct.Parser.html).
* [Reference](../scripts/vt-probe/compare.py) uses the GNOME
  [VTE terminal library](https://gnome.pages.gitlab.gnome.org/vte/gtk4/class.Terminal.html)
  underlying the GTK4 bootstrap. Python GI calls its public feed, cursor,
  text-range and selection APIs directly. These two libraries named
  VTE have different implementations. No comparison of the Rust desktop
  glue or its PTY is implied.
* Same visible rows and cursor can hide distinct histories. Even an
  identical full text snapshot can hide different bracketed paste modes.
  The two Rust controls vary these independently. A pixel surface alone
  cannot recover either input policy or the hidden history.

### Discriminators

The synthetic 102-byte stream spans ten feeds and four width changes.
Two combining marks follow a wide and a narrow base. Split CSI sequences
change bracketed paste and insertion, enter the alternate buffer and
return after scrolling. Grow from 10 to 12 columns and shrink back in
each buffer, then append a line. Each checkpoint measures the surviving
selection before reselecting every active line. The same terminal objects
persist across all steps.

| Observation | Verdict |
|---|---|
| Fixed feed boundaries | OBSERVED 12 of 14 states differ from GNOME VTE. Returning from the alternate screen restores an already damaged primary line. |
| Add one cut after each possible byte count, including both ends | OBSERVED only offsets 22 and 23 alter the candidate trace. Both recover the same result as feeding one byte per call. |
| Small control `éeé`, hex `c3 a9 65 c3 a9` | OBSERVED two of 16 partitions yield `éé`, with cuts after byte 1 alone or after bytes 1 and 4. A bare Rust parser print sink and the terminal grid agree. They share the parser, so these are two observation points on one implementation. |
| Bytewise candidate against original reference feeds | OBSERVED matching dimensions, cursor, text cells including history and fresh all-line selections at all checkpoints. Ten prior selections disagree. Width changes drop the candidate selection while the reference keeps it. Editing a selected line can leave a changed selection on the candidate. |
| Repaint only the reported inclusive intervals | REFUTED for the bytewise trace. Marks change zero-based cells (1,2) and (3,2) outside the reported bounds. Separate single-mark controls reproduce this without any selection. |
| Adjusted replay | OBSERVED all 14 states match. Start a new candidate, feed one byte per call, invalidate a changed selected string and reacquire an identical full-line selection on width changes. Expanding damage two columns to the left covers each changed visible text cell here. |

The comparator checks the reference against a hand-written sequence of
lines and cursor positions. It reads each text column independently.
The cursor and text range APIs use absolute VTE rows. The first occupied
row moved from 0 to 6 on entry and 7 after scrolling. The probe finds
that origin in a bounded scan and cross-checks history depth with the
scroll adjustment. The fixture has ink at the start of each row, no
literal spaces, no soft wraps and at most two history rows. A blank
column and the second half of a wide character both project to empty text.
The candidate checks the distinct wide flags separately. VTE mode bits,
style and damage are outside the common projection.

### Reproduction and limits

Linux x86_64, Rust/Cargo 1.85.1, Python 3.13.5, GNOME VTE 0.80.1,
GTK 4.18.6, Xvfb 21.1.16. Use the system Python with PyGObject,
`gir1.2-vte-3.91`, GTK4, `xvfb-run` and xauth. The script launches
a private Xvfb with TCP disabled, realizes a widget and feeds only the
synthetic bytes. No live display selection, shell, PTY, attachment or
input route is required. The native candidate uses a null event sink
and disables OSC 52.

~~~sh
mkdir -p local-evidence
p=scripts/vt-probe
cargo fetch --locked --manifest-path "$p/Cargo.toml"
cargo fmt --manifest-path "$p/Cargo.toml" --check
cargo clippy --manifest-path "$p/Cargo.toml" --all-targets --locked --offline -- -D warnings
cargo test --manifest-path "$p/Cargo.toml" --locked --offline
cargo run --manifest-path "$p/Cargo.toml" --locked --offline > local-evidence/native.json
cmp "$p/receipts/native.json" local-evidence/native.json
/usr/bin/python3 "$p/compare.py" --verify-receipt > local-evidence/reference.txt
cmp "$p/receipts/reference.txt" local-evidence/reference.txt
# Strict direct parity is a separate gate. It currently fails with exit 3.
/usr/bin/python3 "$p/compare.py"
~~~

Five Rust cases, formatting and strict Clippy passed on the test crate.
The host regression at `2ad3fd68` passed 15 standalone slot tests,
six release-tool tests and 21 headless Cargo tests. The latter used a
clean archive with the previously staged application lock (SHA-256
`12c49df3f0ed48da8df28ee4c6c0dc3c70c8512cf7efcf4f7c7feac4ac8b7aab`)
and `cargo test --no-default-features --locked --offline`. The application
probe returned 96 × 64 RGB, desktop disabled. The application still
lacks a committed lockfile.

The [native output](../scripts/vt-probe/receipts/native.json) includes
the bytes, raw state and both control runs. The
[reference output](../scripts/vt-probe/receipts/reference.txt) was
byte-identical on three successive runs. Receipt verification requires
the observed discrepancies. Inspect changes in either direction before
replacing a receipt. Five edits to temporary comparator copies each
failed an assertion. One-column damage expansion failed at `wide_mark`,
unchanged selection policy at `wide`, ignoring the absolute row origin
at `enter`, zeroing returned history at `return`, and a pixels-only
snapshot at `lead`.

**UNVERIFIED.** These are bounded discrimination tests. The adjusted
path uses a fresh select-all after every observation and copies the
selected text. Equal strings do not establish range or session identity.
No general reflow, arbitrary selection, shaping, clipping or performance
guarantee follows. The damage check covers text cells only. A host must
also invalidate selection, cursor and glyph extents. No product
dependency was adopted. No PTY state, real input, physical X11 or
Wayland, Gibson-composed glyphs or G2 restoration is qualified.

**Next.** Retain the five-byte control when evaluating a parser update.
Require partition-invariant print and grid output, including all 16
partitions above, then rerun the larger fixture without the bytewise
adjustment. Independently exercise wrapped and blank rows, repeated
equal lines, bounded eviction and partial selections across a width
round trip. Test glyph damage against a full redraw before using
incremental presentation. Carry the host mapping generation from the
G2 probe through that comparison.
