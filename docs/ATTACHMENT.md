# Reversible native attachment (proposed protocol)

One host window and tab, same original terminal widget/PTY/shell/history, one active native lease per tab, no other tabs affected. Explicit local policy authorizes the requesting foreground session before issuing a grant. Socket ownership or environment variables alone are not foreground authorization. On detach, crash, lost transport, host cancel or failed negotiation, restore the terminal. Unsupported hosts stay terminal-only by default.

TERMINAL -> PENDING -> NATIVE -> TERMINAL. PENDING may cancel or expire. A host-created grant binds tab lifetime ID, monotonic offer epoch, unique nonce and (in production) authenticated peer/session and foreground identity, protocol version and limits. Stale/forged/wrong-tab messages fail closed. Revoke and invalidate frame queues on restore, capture release, focus restoration and next-frame scheduling. Host owns event-loop transitions.

`src/attachment.rs` contains the Rust host-local Slot model and rejection tests. Linux OS randomness failure leaves state unchanged; exhaustion fails closed. It implements in-memory transitions and exact lease matching only. **Not** authenticated wire protocol, real widget integration, shell restoration, or security certification. Never expose offer() directly to client-controlled bytes. Specify Unix peer credentials, secure endpoint lifetime, descriptor/foreground binding, short-lived grants, framed size limits, timeouts, cancellation, backpressure and denial tests before IPC. No implicit IPC exposure to remote terminal data.

## Acceptance experiment

Start two tabs with distinct shell PID/cwd/env/history sentinels. Launch a synthetic native app from tab A. Record same top-level and tab IDs, zero additional windows, native full-pixel detail, pointer/keyboard focus, resize and shell preservation. Tab B stays independent. Restore on normal exit, cancel, crash, lost IPC, stale lease and wrong-tab mutation; confirm original shell and scrollback through actual probes. Separate window mode remains explicit. Repeat under X11/Wayland where available. Headless state-machine tests do not establish these OS properties.
