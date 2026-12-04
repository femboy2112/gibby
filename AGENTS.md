# Gibby implementation charter

Read [the owner-approved 1.0 specification](docs/GIBBY_1_0_SPEC.md), README.md, Cargo.toml, ROADMAP.md, docs/ARCHITECTURE.md, docs/ATTACHMENT.md, SECURITY.md, docs/VERIFICATION.md and upstream #475/#477 before code changes. The 1.0 spec is normative when earlier documents conflict. Establish exact repo/branch/commit/worktree, dependency versions and baseline commands; preserve the approved branding.

## Binding product direction

**FREE THE TERMINAL. HACK THE PLANET.** Rust-native, direct LibGibson dependency, real Bash/PTY/VT terminal, professional with cinematic flair. Gibson must own every drawable pixel including terminal glyphs; no VTE widget as final renderer, no second compositor, no compulsory cell quantization, no resolution cap at 1080p. GTK4/VTE is a transitional reference adapter only. Evaluate proven VT engines and font/platform libraries; do not reinvent them without evidence. Preserve terminal roots and existing shell semantics.

A native command changes the entire client window like a TV flipping channels, from its actual authorized origin viewport, retaining shell/history/workspace. No extra window unless explicitly requested. Native channel switching, protected host recovery, reversible attachment and generic SDK are mandatory. Unsupported hosts remain terminal-only. No Minerva hard dependency/private assets, no network/AI requirement. Operator control and qualified daily-driver usability are not optional polish.

## Execution discipline

1. Reproduce Rust 1.85/stable builds, commit verified Cargo.lock and use --locked, fix actual baseline issues; preserve reference adapter while extracting VT semantic state. Use exact-head CI and physical probes, not guessed success.
2. Follow ROADMAP.md G0–G6; coordinate upstream native compositor/pixel and VT-semantic access as parallel initial lanes. Upstream owns generic renderer/protocol; Gibby owns host authorization and channel policy.
3. Qualify real terminal behavior and native glyph rendering; compare mature engines against baseline and negative controls. No duplication, early quantization or final opaque terminal widget.
4. Implement window-wide channels and foreground-authenticated lease, scope input, preserve workspace, test two origins, suspension, failure, revocation, fallback and resource limits; generic synthetic consumer first.
5. Deliver daily-driver UX (settings/profile TOML, search, tabs/panes, shell integration, palette/switcher, cinematic theme, accessibility), packaging and release gates. No manual mode-switch maze. Measure before freezing budgets, maintain software rendering and protect input/cancel.
6. Do not mark unrun cells green. Keep raw reproducible receipts; physical X11/Wayland/operator qualification distinct from offscreen and Xvfb. Follow docs/RELEASE_CONTRACT.md and docs/RELEASING.md: autonomously select and prepare qualified 0.x versions, merge release prep and verify automatic publication without asking for per-release approval. License/distribution, stable 1.0 promotion, risk-bearing new authority and default-terminal registration still require separate owner decisions. Feature PRs do not independently bump versions; coordinate one release wave.

Isolated worktrees for parallel workers; no force push, unrelated changes, private data or secrets in public tests. Document versions/choices; no false feature or release claims from specification authorship.
