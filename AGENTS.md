# Gibby implementation charter

Read README.md, Cargo.toml, ROADMAP.md, docs/ARCHITECTURE.md, docs/ATTACHMENT.md, SECURITY.md, docs/VERIFICATION.md and upstream #475/#477 before code changes. Establish exact repo/branch/commit/worktree, dependency versions and baseline commands. Preserve owner-approved branding.

## Binding product direction

Rust-native from day one. Consume LibGibson directly as Rust, not Python, a separate renderer, or an FFI-based Python application. Python in reference/python is historical comparison material only. Keep host adapter replaceable, use upstream compositor when qualified, no speculative duplicate. Daily-driver terminal, not AI launcher. Same-window hosting, original shell/history on exit or crash. HD text and graphics, terminal-first workflow, professional defaults, optional spectacular effects. Terry Davis' Motorcycle: direct, inspectable, user-controllable implementation.

## Next implementation round

1. Establish Rust 1.85 and stable builds, exact dependency lock, headless tests and real GTK4/VTE smoke. Commit generated Cargo.lock once verified; use --locked thereafter. Correct actual API/compiler issues; record run outputs and do not mark an unrun cell green.
2. Qualify PTY/job control, lifecycle, terminal apps, clipboard/paste, resize and keyboard. Compare the archived Python pilot behavior if helpful, but do not extend it. Implement tabs/panes only after baseline. Measure and document exact VT/terminfo and security policy.
3. Coordinate with LibGibson #475. Identify smallest embeddable compositor adapter for pre-quantization pixels/events; reuse pinned raster seam; refresh tested exact upstream commits. GTK4/VTE is an initial host, not the final renderer. No duplicate engine.
4. Implement authorized local foreground-session attachment in the same tab, preserving original PTY/widget/shell/scrollback and visible controls. Peer/session authorization, epoch, dimensions, bounded resources, disconnect/crash and two-tab tests. Local Slot is not authentication.
5. Deliver independently installable Linux candidate with rollback, physical X11/Wayland/operator acceptance and resource contention. No default-terminal changes or tag without explicit owner action.

Separate product from fixtures. Isolated worktrees for parallel workers; no force push, private material or unrelated changes. No screenshot-only acceptance. Document new dependencies, exact versions and license choices. Package 0.0.0 is an unreleased placeholder.
