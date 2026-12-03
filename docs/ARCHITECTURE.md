# Architecture: terminal host, not another renderer

## Boundary

Gibby owns window/tab/pane lifecycle, shell/PTY, VT state/history, focus, terminal policy, preferences, installation and native-view attachment. LibGibson owns generic semantic projection, compositor, source-resolution planes, raster and 3D presentation, typed hit routing, animation and offscreen oracles. Consumers own their application state, tools, permissions, assets and persistence.

```text
ordinary shell <-> PTY <-> VT parser/history <-> terminal glyph plane
                                                    |
Gibson app <-> authorized local attachment <-> native scene/pixel plane
                                                    |
                 Gibby chrome and protected controls
                                                    |
                     LibGibson native compositor
                                                    |
                         OS-owned presentation
```

"OS-owned presentation" means the host receives a legitimate native window/surface from its platform. No foreign-window overlay, global hooks, process injection, or cross-app privilege. A terminal lease is not window ownership.

## Decision G0 (provisional)

GTK3/VTE via system Python is a minimal reference host and executable forcing fixture for the MATE/VTE family. VTE is the terminal component; this is not a second custom VT engine. It can be replaced with a Rust/native host after comparing embedding, throughput, dependencies and lifecycle. Do not prematurely freeze the production language or GUI library. The target engine remains LibGibson, with its existing Rust APIs and compatibility contract. No current LibGibson native API is assumed or linked in this bootstrap.

Reference API: [VTE 2.91](https://gnome.pages.gitlab.gnome.org/vte/gtk3/index.html). GI pilot uses the documented synchronous spawn API for startup only; migrate to cancellable async before production. Compare alternative VTE-host and Rust PTY/VT routes, using exact versions, conformance, keyboard, Unicode, resize, failure and resource measurements. Prototype must not become an independent graphics engine.

## Native path

Retain original source-resolution RGBA/vector/mesh/text until backend projection. Render native text at actual physical pixel size with font shaping, glyph cache and cell alignment where relevant. Native layers and the PTY surface share a compositor, not a shell-overlaid screenshot. Qualified native attachment stays in the launching tab and returns to its original terminal widget. Keep terminal-only backend and explicit separate-window mode.

## Source of truth

Terminal byte stream is untrusted display input. Application semantic state/journal is authoritative for semantic views; PTY history is authoritative only for observed terminal output. Native rendering or clickable pixels do not create permissions. No app-specific assets or authority in library code.

## Upstream integration

LibGibson #439 is an architecture draft, #475 is the P0 execution tracker, #476 is the roadmap draft, #477 establishes Gibby. Refresh branch heads and inspect actual APIs before pinning. The minimum generic host adapter must work for a synthetic external application, not only one consumer. All unsupported GUI/OS features remain explicit.
