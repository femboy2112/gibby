<div align="center">

<img src="assets/brand/gibby.svg" alt="gibby — powered by Gibson" width="740">

[![status](https://img.shields.io/badge/status-engineering%20bootstrap-a78bfa)](ROADMAP.md)
[![LibGibson](https://img.shields.io/badge/engine-LibGibson-a78bfa)](https://github.com/femboy2112/libgibson)
[![CI](https://github.com/femboy2112/gibby/actions/workflows/ci.yml/badge.svg)](https://github.com/femboy2112/gibby/actions/workflows/ci.yml)

</div>

**Terminal heritage. Unrestricted graphical expression.**

Gibby is a Rust-native general-purpose graphical terminal project: excellent at ordinary shells and TUIs, with the goal of hosting a Gibson application in the same tab at full native resolution and restoring the original shell and scrollback. Fast and unobtrusive by default; spectacular when asked. No mandatory AI, network, or cloud account.

## Current state — Rust engineering bootstrap (2026-12-03)

Rust is the application language. Gibby consumes the actual LibGibson Rust crate pinned to v0.9.2 (`dd1bac021db19b5e5077b395a59d3be17f958ce9`); its current RGB plane is transferred to a native GTK texture without cell quantization. GTK4/VTE via Rust bindings is the initial, replaceable native host/terminal adapter. The full Gibson World compositor is an upstream dependency still in development. The historical Python GTK3/VTE pilot lives under [reference/python](reference/python/README.md), **not** the production build, runtime, or CI gate.

| Capability | Status |
|---|---|
| Rust/Cargo scaffold, branding, direct pinned LibGibson raster consumer | Implemented candidate; see exact-head CI |
| GTK4/VTE Rust native shell host | Implemented candidate; smoke test required |
| Host-local attachment lifecycle and rejection tests | Implemented candidate; not wired to IPC or GUI |
| Full native compositor and same-tab application attachment | Planned |
| Tabs/panes, terminal conformance, production security, physical X11/Wayland tests | Unverified / planned |

## Build and try (Linux Mint / Ubuntu)

Use Rust 1.85 or later (1.85 is the target floor, subject to CI). On an Ubuntu 24.04-based desktop:

```sh
sudo apt install libgtk-4-dev libvte-2.91-gtk4-dev pkg-config
git clone https://github.com/femboy2112/gibby.git
cd gibby
cargo run -- --probe
cargo run --release
```

No Python or GI runtime is needed. No root is needed to run Gibby. Ctrl+Shift+C/V copy/paste, Ctrl+Shift+plus/minus/zero zoom; Ctrl+C remains terminal input. Exit the child shell to close the window. This is an early terminal candidate, not a replacement for your installed emulator. Do not use it for untrusted terminal streams pending policy audit.

```sh
cargo test --no-default-features  # headless core, no desktop system libraries
cargo run --no-default-features -- --probe
cargo build
# requires Xvfb and xauth
GSK_RENDERER=cairo xvfb-run -a target/debug/gibby --smoke
```

## Design and development

- [Roadmap](ROADMAP.md) · [Architecture](docs/ARCHITECTURE.md) · [Attachment contract](docs/ATTACHMENT.md)
- [Engineering handoff](AGENTS.md) · [Security](SECURITY.md) · [Verification](docs/VERIFICATION.md)
- [Brand assets](assets/brand/README.md)

Upstream: [LibGibson #475](https://github.com/femboy2112/libgibson/issues/475) (P0 native/same-window gates), [#476](https://github.com/femboy2112/libgibson/pull/476) (roadmap), [#439](https://github.com/femboy2112/libgibson/pull/439) (Gibson World), [#477](https://github.com/femboy2112/libgibson/issues/477) (Gibby product).

License choice and first release remain pending owner approval. The Cargo lockfile must be generated from a qualified build and committed before a distribution candidate. No tag, default-terminal registration, or public API stability promise exists.

**Hack the planet.**
