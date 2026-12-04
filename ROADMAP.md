# Gibby roadmap

**FREE THE TERMINAL. HACK THE PLANET.**

The owner-approved [Gibby 1.0 specification](docs/GIBBY_1_0_SPEC.md) is the normative release contract (2026-12-04). This roadmap supersedes the earlier G0–G4 product ordering. The 1.0 requirements are not optional feature suggestions.

| Gate / working milestone | Deliverable | Evidence |
|---|---|---|
| G0 / 0.1 | Pixel sovereignty: LibGibson native compositor, native text and resolution-independent surface | Actual drawable window, physical pixel/alpha and resize oracles; software path; reconcile #475/#439 |
| G1 / 0.2 | The real terminal: PTY + VT semantics projected by Gibson | Semantic-state access spike, real shell/job control, editors/pagers/mux/SSH, Unicode/VT, glyph alignment, history; compare transitional VTE baseline |
| G2 / 0.3 | The channel: same-window full-client transformation, switching and restoration | Full-window launch from split pane, no extra top-level, exact original PTY/shell/layout/history, focus and failure tests |
| G3 / 0.4 | The application: versioned generic SDK, authenticated host and synthetic consumer | Native text, instrument and animated 3D scene; typed input, origin binding, fallback, adversarial tests |
| G4 / 0.5 | The motorcycle: daily-driver features and signature aesthetic | Tabs, panes, windows, palette/switcher, profiles/settings/TOML, shell integration, themes, accessibility |
| G5 / 0.9 | Release refinement and qualification | Frozen measured resource budgets, endurance, hostile-input suite, software path, physical desktop matrix, package/rollback, license audit |
| G6 / 1.0 | Gibby | Exact-candidate acceptance matrix and live owner acceptance, not a feature-count or screenshot gate |

Working version labels are milestones, not promised tags or a required release for every row. G0 and G1 may proceed in parallel; keep the VTE bootstrap runnable and qualified as a behavioral reference but do not ship it as Gibby 1.0's final renderer. The current pin and 0.0.0 are engineering state. Follow [release contract](docs/RELEASE_CONTRACT.md): autonomous qualified 0.x checkpoints, including 0.0.x before G0; no stable 1.0 or distribution-hold override without owner approval.

## Coordination and dependency gates

[LibGibson #475](https://github.com/femboy2112/libgibson/issues/475) / [#439](https://github.com/femboy2112/libgibson/pull/439) define upstream native presentation work; [#477](https://github.com/femboy2112/libgibson/issues/477) is the original product record; [#476](https://github.com/femboy2112/libgibson/pull/476) is the earlier release roadmap. Reconcile the newer Gibby full-window/pixel sovereignty requirements when upstream work is planned. No duplicate renderer or consumer-specific protocol. Keep current downstream RCs independent of full Gibby productization.

Parallelize stable lanes after freezing contracts. First discriminator: compare feasible VT engine semantic access and native embedding strategies with executable probes; record exact versions, failures and alternatives. Use actual upstream compositor integration, not an unrelated graphical mock. Maintain baseline and negative controls. All gates in the normative spec must pass; no undocumented deferral of mandatory work. Post-1.0 scope is specified there.

## Status

Rust bootstrap CI passed on d14db497d8b15e191698a75eeea941ef6a26e429. Full Gibson-owned terminal rendering, native compositor and authenticated attachment are still blockers. See [verification ledger](docs/VERIFICATION.md). No release date promised.
