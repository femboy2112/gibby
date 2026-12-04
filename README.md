<div align="center">

<img src="assets/brand/gibby.svg" alt="gibby — powered by Gibson. FREE THE TERMINAL. HACK THE PLANET." width="740">

[![status](https://img.shields.io/badge/status-engineering%20bootstrap-a78bfa)](ROADMAP.md)
[![LibGibson](https://img.shields.io/badge/engine-LibGibson-a78bfa)](https://github.com/femboy2112/libgibson)
[![CI](https://github.com/femboy2112/gibby/actions/workflows/ci.yml/badge.svg)](https://github.com/femboy2112/gibby/actions/workflows/ci.yml)

</div>

**The terminal was never supposed to be a limitation on human expression.**

It is an interface to computation. A grammar through which the operator communicates with the machine. Gibby preserves that grammar while liberating its presentation.

Every drawable pixel is available. Every application is a potential graphical world. Every shell remains a real shell.

Professional by default, cinematic by design, inspectable by principle. No compulsory cloud, intelligence or unnecessary abstraction between the operator and the machine.

The terminal is not our universe. It is one way of inhabiting it.

## The 1.0 contract

Gibby is a Rust-native general-purpose graphical terminal, powered by LibGibson. Work in a real shell, launch a supported native application and the **entire window changes channels**, then return to the existing terminal workspace without a new window or replacement shell. Gibson owns all drawable client pixels, including native terminal glyphs. Resolution independent; 1080p is a reference, not a cap. A capable daily-driver even without native applications.

**[Owner-approved Gibby 1.0 specification](docs/GIBBY_1_0_SPEC.md)** · [Execution roadmap](ROADMAP.md)

## Current state — engineering bootstrap

Rust consumes the actual LibGibson crate pinned to v0.9.2 (dd1bac021db19b5e5077b395a59d3be17f958ce9); the current RGB plane transfers to a native GTK texture without cell quantization. GTK4/VTE Rust bindings supply a transitional native host/terminal adapter, not the 1.0 renderer. The full Gibson compositor and terminal semantic integration are development blockers. The historical [Python pilot](reference/python/README.md) is behavioral reference only, not production runtime.

| Capability | Status |
|---|---|
| Rust/Cargo scaffold, branding, direct pinned raster consumer | Bootstrap CI passed on d14db497 |
| GTK4/VTE real PTY smoke | Passed under Xvfb at bootstrap head; not daily-driver qualification |
| Host-local attachment state model | Implemented, not wired to authenticated IPC/GUI |
| Gibson-owned terminal glyphs and native compositor | Planned / upstream dependency |
| Full-window channels and reversible native attachment | Planned |
| Tabs/panes, terminal conformance, production security, physical desktop tests | Unverified / planned |

## Build and try (Linux Mint / Ubuntu)

Use Rust 1.85 or later (1.85 passed bootstrap CI; release MSRV subject to locked qualification). On an Ubuntu 24.04-based desktop:

```sh
sudo apt install libgtk-4-dev libvte-2.91-gtk4-dev pkg-config
git clone https://github.com/femboy2112/gibby.git
cd gibby
cargo run -- --probe
cargo run --release
```

No Python or GI runtime needed. No root needed to run. Ctrl+Shift+C/V copy/paste, Ctrl+Shift+plus/minus/zero zoom; Ctrl+C remains terminal input. Exit child shell to close the window. This is a reference terminal, not a qualified replacement for your installed emulator. Do not use it for untrusted terminal streams pending policy audit.

```sh
cargo test --no-default-features
cargo run --no-default-features -- --probe
cargo build
# requires Xvfb and xauth
GSK_RENDERER=cairo xvfb-run -a target/debug/gibby --smoke
```

## Design and development

- [1.0 specification](docs/GIBBY_1_0_SPEC.md) · [Roadmap](ROADMAP.md) · [Architecture](docs/ARCHITECTURE.md) · [Channels and attachment](docs/ATTACHMENT.md)
- [Engineering charter](AGENTS.md) · [Security](SECURITY.md) · [Verification](docs/VERIFICATION.md) · [Brand assets](assets/brand/README.md)
- Upstream: [LibGibson #475](https://github.com/femboy2112/libgibson/issues/475), [#476](https://github.com/femboy2112/libgibson/pull/476), [#439](https://github.com/femboy2112/libgibson/pull/439), [#477](https://github.com/femboy2112/libgibson/issues/477).

[Release contract](docs/RELEASE_CONTRACT.md) · [Release procedure](docs/RELEASING.md) · [Broadcast naming](docs/RELEASE_NAMES.md). Routine qualified 0.x releases are delegated to the autonomous coordinator and automatic publisher. License/distribution approval is still a hard hold; 1.0 promotion is separate. No default-terminal registration or stable API promise before qualification.

**FREE THE TERMINAL. HACK THE PLANET.**
