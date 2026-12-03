<div align="center">

<img src="assets/brand/gibby.svg" alt="gibby — powered by Gibson" width="740">

[![status](https://img.shields.io/badge/status-engineering%20bootstrap-a78bfa)](ROADMAP.md)
[![LibGibson](https://img.shields.io/badge/engine-LibGibson-a78bfa)](https://github.com/femboy2112/libgibson)
[![CI](https://github.com/femboy2112/gibby/actions/workflows/ci.yml/badge.svg)](https://github.com/femboy2112/gibby/actions/workflows/ci.yml)

</div>

**Terminal heritage. Unrestricted graphical expression.**

Gibby is a general-purpose native graphical terminal project: excellent at ordinary shells and TUIs, with the ability to host a Gibson application in the same tab at full native resolution, then restore the original shell and scrollback. Fast and unobtrusive by default; spectacular when asked. No mandatory AI, network, or cloud account.

## Current state — engineering bootstrap (2026-12-03)

The first executable candidate is a deliberately small GTK3/VTE reference host, not the finished LibGibson renderer. It opens a real terminal widget and runs the configured shell. It establishes the host/product side of the architecture while LibGibson develops the generic native compositor. The separate headless attachment-state contract has executable unit tests, but is **not yet connected to IPC or the GUI**. No native application attachment, production terminal qualification, or full graphical fidelity is claimed.

| Capability | Status |
|---|---|
| Brand, project docs, roadmap, dependency boundary | Committed |
| GTK3/VTE real shell host, bounded scrollback, clipboard keyboard shortcuts, font zoom | Candidate; GUI execution unverified at bootstrap |
| Tab-scoped lifecycle state machine and test suite | Candidate; see CI results |
| Native Gibson compositor, same-tab attachment, tabs/panes, cinematic worlds | Planned |
| X11/Wayland live qualification, security review, packaging, daily driver | Unverified |

## Try the reference host (Linux Mint / Ubuntu)

```sh
sudo apt install python3-gi gir1.2-gtk-3.0 gir1.2-vte-2.91
git clone https://github.com/femboy2112/gibby.git
cd gibby
/usr/bin/python3 -m gibby --probe
/usr/bin/python3 -m gibby
```

Use system Python for distro GI packages. No root is needed to launch Gibby. This is an early candidate; it does not replace your default terminal or configure your shell. Ctrl+Shift+C/V copy/paste; Ctrl+Shift+plus/minus/zero zoom; Ctrl+C remains a terminal input. Exit the child shell to close the window. Do not use this prototype for untrusted terminal streams pending the terminal policy audit.

```sh
python3 -m unittest discover -s tests -v
python3 -m compileall -q gibby tests
# Real PTY spawn/exit probe under a virtual X11 display; requires Xvfb and xauth.
xvfb-run -a /usr/bin/python3 -m gibby --smoke
```

## Design

- [Roadmap and acceptance gates](ROADMAP.md)
- [Architecture and upstream boundary](docs/ARCHITECTURE.md)
- [Same-window attachment contract](docs/ATTACHMENT.md)
- [Engineering handoff](AGENTS.md)
- [Brand assets](assets/brand/README.md)
- [Security boundaries](SECURITY.md)
- [Verification ledger](docs/VERIFICATION.md)

Upstream: [LibGibson #475](https://github.com/femboy2112/libgibson/issues/475) (P0 native/same-window gates), [#476](https://github.com/femboy2112/libgibson/pull/476) (roadmap), [#439](https://github.com/femboy2112/libgibson/pull/439) (Gibson World), [#477](https://github.com/femboy2112/libgibson/issues/477) (Gibby product).

License selection is pending owner approval. No release tag, default-terminal registration, or public API stability promise exists.

**Hack the planet.**
