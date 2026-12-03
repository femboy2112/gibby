# Reversible native attachment (proposed protocol)

## Invariants

One host window and tab, same original terminal widget/PTY/shell/history, one active native lease per tab, no other tabs affected. Explicit local policy authorizes the requesting foreground session before issuing a grant. Socket ownership or environment variables alone are not foreground authorization. On detach, crash, lost transport, host cancel or failed negotiation, restore the terminal. Unsupported hosts stay terminal-only by default.

## Lifecycle

TERMINAL -> PENDING -> NATIVE -> TERMINAL. PENDING may cancel or expire. A host-created grant binds tab lifetime ID, monotonic epoch, unique nonce and (in production) authenticated peer/session and foreground identity, protocol version and limits. Stale/forged/wrong-tab messages fail closed. Revoke and invalidate frame queues on restore, capture release, focus restoration and next-frame scheduling. Host owns event-loop transitions.

The Python Slot model implements only in-memory transitions and exact lease matching. It is deliberately **not** an authenticated wire protocol, not tied to a real widget, and not evidence of shell restoration. Do not expose Slot.offer() through client-controlled bytes. Before adding IPC, specify Unix peer credentials, secure per-user endpoint lifetime, descriptor/foreground binding, single-use short-lived grants, framed size limits, timeouts, cancellation, backpressure, bounded allocations, and denial tests. No implicit IPC exposure to remote terminal data. Prefer host-owned embedding over foreign window reparenting.

## Acceptance experiment

Start two tabs with distinct shell PID/cwd/env/history sentinels. Launch a synthetic native app from tab A. Record same top-level and tab IDs, zero additional windows, native full-pixel source detail, input/pointer focus, resize and shell preservation. Tab B stays independent. Restore on normal exit, cancel, crash, lost IPC, stale lease and wrong-tab mutation; confirm original shell and scrollback via actual shell/terminal probes. Explicit separate-window mode is separate. Repeat under X11/Wayland when available. Headless state-machine tests do not establish these OS properties.
