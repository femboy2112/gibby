# Gibby 1.0 — Product and Engineering Contract

**FREE THE TERMINAL. HACK THE PLANET.**

Status: owner-approved product direction, 2026-12-04. This is the normative target, not a claim that 1.0 has been implemented or released. It supersedes conflicting earlier design proposals in this repository. Detailed implementation choices remain subject to evidence; changes to mandatory product requirements require owner approval.

## 1. Mission and invariants

Gibby is a Rust-native, general-purpose graphical terminal powered by LibGibson. It is an excellent terminal even if its operator never launches a Gibson application. Its defining innovation is that a real terminal session can give way to an entire native graphical world in the same window, then return without losing the underlying terminal workspace.

The terminal is an interaction grammar, not a graphical constraint.

- **Pixel sovereignty:** LibGibson controls every addressable pixel of the supported drawable client surface. No obligatory conversion to cells, ANSI, braille, low-resolution bitmaps or a foreign terminal widget's final presentation. The OS/window manager retains authority over its decorations, other windows, display composition and system input.
- **Terminal sovereignty:** real shells, PTYs, VT semantics, history, keyboard workflows and ordinary local/remote applications remain first-class.
- **Presentation sovereignty:** an authorized native application can inhabit the full drawable window, not just an image rectangle or an embedded pane.
- **Operator sovereignty:** the operator can switch channels, revoke a lease, recover the terminal, change appearance and inspect behavior; no application can suppress protected host controls.
- **Architectural sovereignty:** LibGibson owns the generic rendering and composition stack; Gibby owns terminal/product policy. External libraries may implement standard mechanisms, but cannot dictate the final display architecture.

Professional with cinematic flair is the default aesthetic: precise, crisp, restrained and fast, with intentional motion and atmospheric character. Effects are subordinate to text, input and accessibility. Terry Davis' Motorcycle ethos: direct, inspectable, configurable operation rather than an opaque framework or toggle maze.

No mandatory network, AI, cloud account, telemetry, browser runtime, Electron or Python runtime. Linux first. No automatic changes to the user's default terminal.

## 2. Ownership and architecture

```text
  shell/process <-> PTY <-> VT state + history       native application
                              |                             |
                   semantic terminal view      negotiated scene/frame + intents
                              |                             |
              Gibby window/channel lifecycle, focus, policy and protected controls
                                        |
                  LibGibson native text/glyph/raster/vector/3D compositor
                                        |
                  thin platform surface adapter (software / qualified GPU)
                                        |
                              drawable client pixels
```

| Gibby owns | LibGibson owns | Consumer owns |
|---|---|---|
| Shell/PTY, terminal state and history, tabs/panes/windows | Generic scene/layout/projection and native compositor | Application state and logic |
| Profiles, settings, terminal policy, clipboard, install | Native glyph/text rendering, raster, vector, alpha, effects, 3D presentation | Data, tools, permissions, application assets |
| Channel management, foreground authorization, leases, host focus and recovery | Generic native surface, frame and typed input contracts | Session lifecycle and native/terminal fallback using shared state |

Rust and a direct, explicit LibGibson pin are mandatory. Use mature VT/PTY, font shaping, GPU and window-system libraries where warranted. An opaque VTE widget controlling terminal glyphs or final presentation is acceptable **only as a transitional reference implementation**, never as the 1.0 renderer. Extract/evaluate semantic VT state (grid, style, modes, cursor, history, selection, damage) from a suitable engine and project it through LibGibson. Do not recreate mature VT behavior merely for ideological purity. Do not duplicate the LibGibson compositor in Gibby. A thin GTK, winit or other platform adapter may handle window creation, events and buffer presentation if it preserves the contract; choose via comparative probes, not brand preference.

Upstream coordination: [LibGibson #475](https://github.com/femboy2112/libgibson/issues/475), [#477](https://github.com/femboy2112/libgibson/issues/477), [#439](https://github.com/femboy2112/libgibson/pull/439), [#476](https://github.com/femboy2112/libgibson/pull/476). The earlier VTE-as-final-host and pane-only view are superseded for Gibby 1.0. Upstream generic embedding may still support smaller surfaces for other consumers. Do not block existing consumer RCs on Gibby's product release; do not require Minerva to ship 3D or native mode in its own 1.0. Use synthetic public fixtures; no private downstream assets or code.

## 3. Terminal equivalence and 1.0 shell scope

Run actual Bash and user-selected executable shells in real controlling PTYs. Do not implement a replacement Bash or reinterpret ordinary shell grammar. Pipes, redirection, quoting, expansion, scripts, environment, exit status and job control are shell behavior. Aim at Bash workflow equivalence; deliver a sane, qualified subset rather than claiming total shell or xterm parity.

Mandatory:
- Spawn/reap children, foreground/background process groups, signals, Ctrl+C/D/Z, resize/SIGWINCH, cwd, environment, normal exit, busy-session close policy and errors.
- Document qualified VT/terminfo profile: cursor/modes, SGR/truecolor, alternate screen, erase/insert, autowrap/scrolling, bracketed paste, mouse reporting, modifier/function keys. Advertise only tested capabilities; test unsupported cases.
- Unicode combining and wide glyphs, emoji/fallback fonts, box drawing, monospaced alignment, cursor/selection, font zoom, Unicode width policies, input methods and native keyboard routing.
- Bounded scrollback, selection, copy/paste, search, optional explicit export; maintain alternate-buffer and history semantics.
- Tabs, horizontal/vertical panes, pane resize/maximize, independent PTYs and history, navigation, multiple windows, fullscreen and geometry.
- Test actual Bash, Zsh, Fish, Vim/Neovim, Nano, less, htop, tmux and SSH within the advertised profile. Not every feature of every application is promised.
- Optional transparent Bash integration: prompt/command boundary markers, exit status, cwd awareness, previous-command navigation and output search; native graphics augmentation seam. Baseline terminal must work without any shell integration. Shell completion remains shell-owned. Treat markers/OSC as display metadata, not authenticated control authority. No implicit modification of shell startup files.

## 4. Channel model — like a television changing channels

A channel is a presentation context associated with a live session. The ordinary terminal workspace (possibly many tabs/panes) is one presentation context; native applications, graphical instruments, simulations and scenes are other channels. **Launch a supported application from a shell and the whole window should read like a television flipping channels.** The originating pane identifies the authorized session; it does not bound the native display to that pane.

### 4.1 Full-window lifecycle

1. Local foreground application discovers the actual host and negotiates an authorized presentation lease; failure stays terminal-only.
2. Preserve the originating terminal workspace, PTY, process identity, terminal state/history, tab/pane geometry and focus. Do not spawn a replacement shell or additional top-level window.
3. Stage the native presentation and transition the **entire drawable client window** to it, including the normal terminal chrome if the scene requests it. A brief configurable cinematic transition is allowed, never a blocking effect. Host recovery controls remain independently available and cannot be overdrawn or disabled by the consumer.
4. Route keyboard, pointer, IME and focus exclusively to the selected channel; host shortcuts/modal policy retain precedence. Other sessions can continue running. Hidden presentation work should be throttled/suspended, not shell processes silently killed or stopped.
5. On user channel switch, keep live session state and distinguish hidden-but-attached from detached. Allow the operator to inspect/switch/revoke active channels. A return to an originating terminal while its foreground application remains alive is **not** a guarantee of a shell prompt.
6. On normal client exit, cancel, crash, failed negotiation or IPC loss, revoke as appropriate, invalidate queued frames/capture, restore the existing workspace and foreground/focus semantics. Normal shell job control determines when the prompt returns. Never inject arbitrary commands to manufacture restoration.

One active native lease per originating viewport in 1.0; at most one selected full-window channel per window. Multiple independent origin sessions/leases may exist. Identity follows the actual origin window/tab/pane lifetime, not a mutable label. A shell session can keep producing output while hidden, subject to ordinary bounded retention. Cross-window/tab/pane takeover is forbidden. Closing windows/panes, suspending/resuming a channel, resizing, losing a transport and revocation have explicit state transitions. See [ATTACHMENT.md](ATTACHMENT.md).

### 4.2 Host capability selection

| Launch context | Default |
|---|---|
| Qualified Gibby local foreground session | Automatic native channel negotiation |
| Ordinary unsupported graphical terminal (including stock MATE Terminal) | Remain in launching terminal using ANSI/Unicode |
| SSH / real TTY | Terminal backend |
| Explicit standalone native option | Open a separate native window if supported |

A process in a foreign PTY does not own its terminal emulator's window. No foreign-window injection/reparenting hacks, global hooks, unexpected popups or inferred permissions from DISPLAY/WINDOWID. Preserve explicit terminal-only and standalone choices through the generic consumer interface. An unsupported launch is not an error requiring a new window.

## 5. Generic native application protocol

Working name: **GAP — Gibson Application Protocol**; naming and wire details are not yet frozen. Generic presentation capabilities, surface and typed input contracts belong upstream in LibGibson; Gibby owns the authenticated host policy and implementation. Ship a documented versioned Rust client/SDK and synthetic example independent of Minerva. Do not create a competing upstream protocol. Reconcile with existing Gibson World and terminal lease contracts before stabilization.

Required negotiation: version, feature flags, actual origin, viewport/physical pixels/logical geometry/DPI, formats, resource limits, epochs, lease lifetime; grant or structured rejection/fallback. Required operations: begin/activate, frame/scene submission, resize and scale, keyboard/pointer/IME/focus, typed events, suspend/resume, disconnect, cancel/revoke, detach. Transport design must be bounded and testable. A grant confers presentation rights only, never shell execution, file access, other viewport authority or host permission escalation.

Local IPC must authenticate peer and bind foreground session/PTY/viewport to a host-authorized lease; environment and socket ownership alone do not authorize attachment. Authenticate local peer, validate origin/foreground identity without stale PID assumptions, bind protocol version, unique nonce, epoch, limits and lifetime; reject stale, replayed, forged and cross-origin requests. Unsupported clients fall back safely. Remote native channels are deferred. Same-user OS trust boundary is not a general process sandbox. See [ATTACHMENT.md](ATTACHMENT.md) and [SECURITY.md](../SECURITY.md).

## 6. Pixel sovereignty and native rendering

The 1080p idea is an ethos, not a fixed framebuffer contract. For **every supported drawable surface W × H**, the Gibson stack must independently determine all W × H addressable output pixels. Resolution is negotiated according to actual backend, size, scaling and resource limits. Native content is not restricted by the terminal's row/column grid. Preserve source detail until projection; no claim that absent source detail can be magically recovered.

Mandatory: native font shaping/antialiasing and cell alignment, selectable/copyable text where meaningful, independent RGB/RGBA, vector paths/shapes/gradients, retained layers with clipping/transform/z-order/alpha, animation cadence/damage, typed hit identity, native pointer/keyboard input, offscreen oracle, and a synthetic independently animated 3D scene through upstream LibGibson. Keep semantic and terminal projections coherent. Native terminal glyphs, text, scenes, effects and host chrome must all be Gibson-composed; platform presentation is not a second layout engine.

Support resize and DPI/fractional scaling where available. 1920×1080 progressive pixels is a useful reference capture, not a cap or minimum; test smaller and larger/HiDPI surfaces, non-cell-aligned dimensions and odd-sized edges. Predeclare supported resource limits. No guarantee of 60 FPS at arbitrary resolution/hardware. Software CPU rendering mandatory; use qualified acceleration when beneficial.

Pixel oracle: render deterministic isolated one-pixel detail, independent alpha edges, sharp text/cursor and overlay at exact target dimensions; test last row/column and resize/DPI. Negative controls that force early cell quantization, fixed resolution scaling, or an opaque independently rendered VT widget must fail the relevant oracle. Include real native window evidence; offscreen captures alone cannot establish input, focus, window identity or operator experience.

## 7. Daily-driver UX

- Professional cinematic signature theme out of the box; restrained transitions/glow/scanline/phosphor effects with configurable strength and reduced motion. Readability and predictable response first. Classic/minimal and high-contrast alternatives. No compulsory motion, no seizure-inducing flashing defaults.
- Declarative theme/profile data: ANSI palette, foreground/background, cursor/selection, fonts/size/spacing, tabs/chrome/panes, padding/borders, background images/opacity where supported, bounded effects, native layers; no executable theme code.
- Single authoritative configuration model: searchable visual settings and live preview plus documented TOML in XDG directories, profile/theme import/export, validation, reset, atomic persistence, safe-mode recovery. Layout restore recreates layouts/profiles, not dead processes.
- Searchable command palette; keyboard-first navigation; lightweight channel switcher, protected recovery action, accessible controls independent of scene state. Screen-reader/accessibility integration and focus semantics are release gates, not an assumption from a custom-rendered canvas.
- No need to manually toggle native mode per application. Expose automatic/performance/balanced/fidelity/recovery modes; auto is default. Degrade optional visual work before text, input or stop/cancel.
- Proposed configurable shortcuts: Ctrl+Shift+T new tab, N new window, W close pane, H/D split, C/V copy/paste, F search, P palette, +/-/0 zoom; F11 fullscreen; Ctrl+Shift+Escape protected return/recovery (qualify desktop conflicts and provide alternate accessible route). Do not intercept ordinary Ctrl+C/D/Z when the PTY has focus. Exact shortcut schema is an implementation default, not an owner mandate.

## 8. Resource and reliability contract

Compare to the reference VTE/MATE-style terminal on a declared host; capture versions, CPU/GPU, RAM/swap, display scale, workloads and measurement method. Freeze thresholds after baseline and before holdout/release qualification; do not change thresholds retroactively to pass.

Proposed targets (unmeasured): idle static terminal <=1% of one logical CPU; local input-to-visible-response p95 <=50 ms ordinary load and <=100 ms under a defined bounded heavy CPU/memory workload; 60 FPS demand-driven native target, 30 FPS software target for a defined HD scene; eight-hour endurance and 1,000 attach/detach cycles. Measure p95/p99, cancellation latency, frame cost, idle work, RSS/VRAM, memory/swap pressure, per-pane growth, retained history and leaks. No unconditional FPS promise. Publish bounded memory/frame/queue/IPC limits and backpressure. Never let an ambient animation, unresponsive client or frame flood starve protected host input. Hidden scenes should not render continuously. Test under concurrent inference-like workload; the terminal remains usable on modest hardware without a discrete GPU.

## 9. Security, privacy and failure

Operator actions have host authority; PTY/SSH bytes have terminal display authority only; authorized native frames/events have only scoped negotiated capabilities; themes are declarative data. Host independently owns protected controls, clipboard policy, focus, process lifecycle, explicit links and permissions. No escape-sequence command execution or implicit native attachment/clipboard writes; audit OSC and parser budgets. Do not claim sandboxing or authority over unrelated processes.

No telemetry, ambient capture, persistent transcript recording or uploads by default. Explicit history export only; settings expose clear deletion of Gibby-owned data/history/cache/layouts without erasing shell histories or unrelated data. Redact receipts and logs. Test hostile streams, IPC, dimensions, resource exhaustion, stale frame, wrong origin, paste/URL policy and cancellation. See SECURITY.md.

Recovery: invalid config -> safe defaults/diagnostic; native loss -> existing terminal workspace; negotiation failure -> ordinary terminal; supported graphics failure -> software fallback; overload -> optional effects first; shell exit -> profile policy; host crash -> configuration/layout recovery only (no claim killed PTYs survive). Host recovery must work even if consumer stops rendering or processing input. Preserve actual processes and state within the surviving host, subject to normal process behavior.

## 10. Release and distribution

Linux first: primary Linux Mint/Ubuntu 24.04-based MATE/X11 qualification; qualify actual X11 and Wayland environments before claiming support. CPU software path mandatory; GPU acceleration qualified on tested configurations. No claim of every Linux distro/display backend. Windows/macOS deferred. Installable versioned binary/package (prefer .deb plus reproducible source build), desktop icon/launcher, safe install/uninstall/rollback, documentation and optional explicit default-terminal registration. Cargo.lock committed; qualified MSRV and stable builds with --locked; exact upstream pin, dependency/license audit and clean release receipts. No automatic install/default changes. Routine 0.x release preparation and publication are delegated under [RELEASE_CONTRACT.md](RELEASE_CONTRACT.md); license/distribution and stable 1.0 approval remain separate. No version changes solely from this product specification.

Proposed CLI: gibby [--help | --version | --doctor | --probe | --safe-mode | --profile NAME | --working-directory DIR | --new-window | -- COMMAND ARG...]. Version/probe/doctor work without display where applicable; report actual capabilities. Preserve bootstrap --smoke as a test path until replaced with a qualified equivalent. Flags subject to CLI interoperability tests.

Licensing: owner intent is permissive use with attribution, as-is/no warranty and limitation of liability ("provided as is, dont be stupid, dont sue me, please give me credit"). Choose established compatible license after dependency/distribution audit and owner decision; MIT is a candidate, not a decision. No license grant implied by this specification, no invented custom legal terms, and final license is a distribution blocker.

## 11. Binding 1.0 gates

All mandatory gates must pass at the exact release candidate and qualified upstream pin. No passing screenshot substitutes for runtime evidence; no unrun matrix cell is green.

| Gate | Acceptance |
|---|---|
| Pixel sovereignty | Real native window and exact-size offscreen frame; independent per-pixel/alpha/text oracles across resize and DPI; Gibson-owned terminal glyphs and composition, software path, synthetic animated 3D surface. |
| Terminal | Real PTY/job control/exit/resize, supported VT and Unicode fixtures, actual shell/editor/pager/multiplexer/SSH workflows, history/search/selection/clipboard, terminal compatibility baseline. |
| Channels | Launch from pane in split/tab workspace; full client view in same top-level window, no additional window or replacement shell; switch among live channels; actual original shell PID/cwd/env/history/layout/focus restored. Normal exit, client crash, disconnect, cancellation, two tabs/panes/windows. |
| Protocol | Versioned Rust SDK and generic demonstration; local authorized foreground binding; replay, stale frame, wrong origin, background, malformed and denied cases; fallback on unsupported host. |
| Daily driver | Tabs/panes/windows, profiles, keyboard workflows, palette/switcher, safe TOML + visual settings, optional Bash integration, professional cinematic theme, custom declarative themes and accessibility. |
| Performance | Frozen budgets, resource limits, ordinary and heavy-load latency, endurance, attach stress, hidden-scene throttling, CPU-only qualification, measured fallback under contention. |
| Security | Hostile terminal/IPC/frame fixtures, clipboard/link policy, protected recovery, process isolation and privacy tests; bounded logs and data deletion. |
| Packaging | Reproducible locked Rust builds, exact dependencies/license, actual supported desktop matrix, install/uninstall/rollback and operator docs. |
| Operator | Normal development session; full-window channel transformation and restoration under load; actual live inspection and owner approval of experience. |

Flagship experiment: work in Bash, edit with Neovim, compile, split panes, launch a generic mathematical instrument and observe same-window TV-like channel change; switch to another terminal while compilation runs; return to the native app; exit/crash/disconnect and prove original shell and layout restored. Exercise resize, DPI, stale tokens, denied foreground attachment, focus and memory pressure. A real downstream consumer such as Minerva is an additional integration target when ready, **not** a dependency for the generic public 1.0 qualification.

## 12. Scope and sequencing

Required: the general architecture, full-window channels, Gibson terminal/native rendering, actual shell interoperability, basic Bash integration, configurable cinematic defaults, ordinary emulator daily-driver features, native SDK, native 3D demonstration, software path, accessibility, adaptive resources, security and Linux installation. The system must feel coherent rather than layered with manual switches.

Deferred: arbitrary executable plugins, unrestricted user shader environment, remote native transport, distributed/persistent PTY sessions, built-in AI, custom VT engine unless existing engines demonstrably obstruct the contract, desktop-wide overlays, Windows/macOS, exhaustive inline image-protocol coverage, advanced character physics/authoring, rich pipeline instrumentation.

See [ROADMAP.md](../ROADMAP.md) for execution order. The native compositor, VT semantic access and foreground-authenticated attachment are open engineering dependencies. The bootstrap's passing CI is not evidence that these gates are met. Exact thresholds, protocol name, API, adapter and VT engine remain engineering proposals until qualified.
