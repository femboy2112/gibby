# Architecture: Gibson-owned presentation, real terminal semantics

The [Gibby 1.0 specification](GIBBY_1_0_SPEC.md) is normative. Gibby owns process/window/channel lifecycle, PTY/VT state and history, tab/pane/workspace model, focus, preferences, installation, policy and native presentation authorization. LibGibson owns generic semantic projection, terminal glyph presentation, compositor, source-resolution planes, text, raster/3D presentation, typed hit routing, motion and offscreen oracles. Consumers own application state, tools, permissions, assets and persistence.

```text
 shell <-> PTY <-> VT parser/state/history -> terminal semantic scene
 Gibson app <-> authorized local attachment -> native scene/frame + intents
                                 |
           Gibby channel/window management + protected controls
                                 |
              LibGibson native compositor and glyph renderer
                                 |
                thin platform presentation adapter / pixels
```

A channel can take over the **whole drawable client window**, even when launched from a pane. Origin identity is pane-scoped; display extent is window-scoped. Preserve the existing workspace; no extra window or replacement shell. See [attachment contract](ATTACHMENT.md). Platform-managed decorations and foreign windows are outside Gibby's authority.

## Current Rust bootstrap (not the final architecture)

- Rust application; no Python in the shipped runtime. Archived Python pilot is behavioral reference only (7ef1393dcb6ae2093f8c5197914f0646507a1da8).
- src/attachment.rs: trusted host-local slot transitions, not authentication or GUI.
- src/cli.rs: initial command/shell validation.
- src/graphics.rs: genuine pinned LibGibson RGB plane; bridge proof, not full compositor.
- src/desktop.rs: GTK4/VTE reference host with its own terminal glyph renderer, real PTY and texture/chrome.
- Cargo.toml: direct LibGibson v0.9.2 exact pin dd1bac021db19b5e5077b395a59d3be17f958ce9, vte4 = 0.8.0 adapter, Rust 2021, Rust 1.85 bootstrap CI, headless build excludes GTK/VTE. Committed lockfile still required.

Owner clarification 2026-12-04: VTE-rendered widgets are bootstrap/reference only. Gibson must own terminal glyphs, native application graphics and final drawable composition by 1.0. GTK itself is not forbidden as a thin native surface/event adapter. Investigate VT parser/state alternatives, semantic grid/history access, selection, modes, width, damage, PTY/job control, font shaping, software and GPU presentation. Compare actual compatibility and resource use; do not reimplement mature machinery absent a demonstrated obstruction. No duplicate compositor or early cell conversion. Native resolution is negotiated; 1080p is a reference, not a cap. Preserve semantic cells for terminal semantics, source assets for native graphics, and the full pixel path for presentation.

## Upstream and interface discipline

Coordinate with LibGibson #475/#477/#439/#476. Refresh exact heads and upstream native contracts; version pins and receipts before claiming implementation. Generic application protocol/SDK (GAP working name) must use the shared upstream scene/surface/input contract; Gibby implements host policy, not consumer logic. A terminal byte stream is untrusted display input. Application journals and PTY history retain their own authority; rendering pixels does not grant permission. No foreign-window overlays, global hooks, unrequested new windows or private downstream assets. Use a synthetic public consumer.
