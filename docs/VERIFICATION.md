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
