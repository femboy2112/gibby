# Gibby implementation charter

Read README.md, ROADMAP.md, docs/ARCHITECTURE.md, docs/ATTACHMENT.md, SECURITY.md, docs/VERIFICATION.md and upstream #475/#477 before code changes. Establish exact repo/branch/commit, worktree, dependency versions and baseline commands. Preserve owner-approved branding and product direction.

## Owner intent

A daily-driver terminal, not an AI launcher. Same-window native application hosting, original shell and scrollback restored on exit/crash. Sharp full-HD native text and graphics, terminal-first workflow, professional defaults and optional spectacular graphics. Terry Davis' Motorcycle: direct, understandable, user-controllable implementation, not a dependency or settings maze.

## Next implementation round

1. Pull exact main and upstream current source. Run headless tests; run VTE smoke on Linux and record real output. Fix real API mismatches, GTK event and child lifecycle; do not mark an unrun cell green.
2. Make the pilot usable: ordinary shell, exit handling, copy/paste, reliable resize and actual job control, then tabs/panes. Test real terminal apps and document terminfo profile and security policy. Prefer VTE/proven components over writing a VT parser without evidence.
3. Coordinate with LibGibson #475. Identify the smallest embeddable compositor adapter that can receive pre-quantization pixels and native events. Keep the product independent of an unmerged API; pin exact tested upstream commits when available. Do not duplicate LibGibson's generic scene engine or pretend the current VTE host links it.
4. Implement authorized local foreground-session attachment to the existing tab; preserve the original PTY, widget, shell, scrollback and host controls. Validate peer identity, authorization, epoch, dimensions and resource bounds; do not treat the local Slot model as authentication. Run actual disconnect/crash and two-tab tests.
5. Deliver an installable Linux candidate with documented rollback/no default-terminal changes. Test X11 and Wayland separately, real operator checkpoints, exact-head evidence and inference-like resource contention. Do not tag/release without owner approval.

Separate pilot from production features. Use isolated worktrees for parallel agents; no force-push, private material, or opportunistic unrelated changes. No claims of physical/visual tests from headless CI alone. Any new dependency or license choice needs documented justification; package 0.0.0 is a placeholder, not a release.
