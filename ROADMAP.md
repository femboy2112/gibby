# Gibby roadmap

**Defining goal:** a general-purpose terminal emulator that can host Gibson-native graphical applications inside the very same window/tab.

Upstream product record: [#477](https://github.com/femboy2112/libgibson/issues/477). Native compositor and minimal same-window hosting remain first-order upstream priorities [#475](https://github.com/femboy2112/libgibson/issues/475); full Gibby product polish is independent and must not delay the current consumer RC train.

| Gate | Deliverable | Evidence required |
|---|---|---|
| G0 | Reference host + architecture + branding | Real shell spawn probe, local lifecycle tests, dependency audit, exact baseline |
| G1 | Real terminal | Job control, shell/TUI/editor/pager, ANSI/Unicode, scrollback, clipboard, resize and error paths |
| G2 | Same-tab Gibson-native app | Original shell/PTY retained, no extra window, source-resolution compositor, focus, typed events, crash recovery, two tabs |
| G3 | Daily driver | Tabs/splits, profiles, shortcuts, command palette, search, theming, installation and accessibility |
| G4 | Spectacular graphical world | GPU/software parity, restrained defaults, optional CRT/particles/shaders/instruments, 3D scenes, custom layers and motion |

## Cross-cutting release blockers

- Native 1920×1080 progressive reference (not a resolution cap), HiDPI and resize; real window/operator gate plus offscreen captures, font and source-pixel fidelity oracles.
- Ordinary terminal functionality remains first-class; correct VT profile, real shell, actual applications, remote SSH fallback, keyboard workflows, bounded history, no implicit global input.
- Same-window/tab identity, no hidden second top-level window, exact original shell/scrollback on restore; negative controls for wrong tab, replay, cancellation and disconnect.
- Baseline-driven latency, idle work, CPU/RSS/VRAM, swap and inference contention; degrade ambient graphics before text/input/cancel.
- Local security/IPC and hostile terminal output review; least privilege, no remote authority from bytes, no automatic default emulator changes.
- Explicit versioned upstream pins and separate physical X11/Wayland/desktop qualification.

## Release discipline

Do not count roadmap entries as implemented. No fixed release date or public v1.0 promise. First useful candidate must be genuinely usable. Future native work is gated on the upstream compositor contract; no duplicate renderer. Owner confirms license, final version and release.
