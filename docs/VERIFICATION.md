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
