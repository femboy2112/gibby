# Architecture: Rust host, not another renderer

Gibby owns window/tab/pane lifecycle, shell/PTY, VT state/history, focus, terminal policy, preferences, installation and native-view attachment. LibGibson owns generic semantic projection, compositor, source-resolution planes, raster and 3D presentation, typed hit routing, animation and offscreen oracles. Consumers own application state, tools, permissions, assets and persistence.

```text
ordinary shell <-> PTY <-> VT parser/history <-> terminal glyph plane
                                                    |
Gibson app <-> authorized local attachment <-> native scene/pixel plane
                                                    |
                 Gibby chrome and protected controls
                                                    |
                     LibGibson native compositor
                                                    |
                         native window/surface
```

## Binding direction — Rust, 2026-12-03

Owner correction: Gibby is Rust-native, not a Python application. Use LibGibson directly as a Rust dependency and reuse its contracts. The Python pilot (commit `7ef1393dcb6ae2093f8c5197914f0646507a1da8`, CI run 47226765089) is archived for behavioral reference only. No Python in the shipped application or primary build.

- `src/attachment.rs`: trusted host-local lifecycle; independent of desktop and transport.
- `src/cli.rs`: command/shell validation.
- `src/graphics.rs`: actual pinned LibGibson RGB plane, direct pixel transfer, testable headlessly. This is a small bridge proof, not the full native compositor.
- `src/desktop.rs`: replaceable GTK4/VTE adapter, asynchronous shell spawn, native texture/chrome, scoped key events. VTE currently provides the terminal widget and glyph rendering.
- `Cargo.toml`: direct exact LibGibson pin at `dd1bac021db19b5e5077b395a59d3be17f958ce9` (v0.9.2), Rust 2021, candidate floor 1.85. Desktop feature default on; headless build has no GTK/VTE dependency. Lockfile and exact toolchain qualification must precede release.

## G0 adapter decision (provisional)

Use Rust `vte4 = 0.8.0` (GTK4 0.9 / GLib 0.20 family) against the Ubuntu 24.04 VTE GTK4 development package. The [published Rust VTE API](https://docs.rs/vte4/0.8.0/vte4/) supplies native GTK4 bindings. This is a terminal interoperability baseline, not a mandate to make GTK the long-term renderer. Keep the adapter isolated. Compare PTY/VT state alternatives and upstream embeddable compositor on measured evidence, including build size, focus, resize, terminal conformance and CPU/memory pressure.

## Native path

Retain original source-resolution RGBA/vector/mesh/text until backend projection. Current pinned LibGibson offers real software rasters but no qualified general native window compositor; its raster size bound is not a permanent desktop resolution limit. Extend upstream rather than fork it. Native text at actual physical pixel size, proper font shaping, glyph cache and cell alignment. One compositor shared by native and terminal projections; no stretched cell screenshot. Qualified attachment stays in the launching tab and returns to its original terminal widget. Preserve explicit separate-window and terminal-only modes.

Terminal byte stream is untrusted display input. Application semantic journal is authoritative for semantic views, PTY history for observed terminal output. Rendering or clickable pixels do not create permissions. No foreign-window overlays, global hooks or private consumer assets.

## Upstream

LibGibson #439 architecture draft, #475 P0 execution tracker, #476 roadmap, #477 product. Refresh actual upstream source and exact heads before bumping the pin; use a generic synthetic consumer for native embedding tests. No claim of completed compositor or physical qualification from this scaffold.
