# Reversible native channels — proposed protocol implementation

Normative product requirements: [Gibby 1.0 specification](GIBBY_1_0_SPEC.md), sections 4–5. Earlier pane/tab-only presentation is superseded: launch origin identifies a real terminal viewport; a granted native channel inhabits the whole drawable client window, preserving the original workspace. Only one selected channel per window; one active lease per origin viewport. Other terminal sessions and authorized hidden native channels may remain live. Host-owned recovery remains accessible.

## Lifecycle

```text
 TERMINAL -> PENDING -> NATIVE_VISIBLE <-> NATIVE_HIDDEN
    ^          |             |                 |
    +----------+-------------+-----------------+
       denial/expiry/detach/revoke/exit/lost IPC
```

Separate viewport/lease state from selected window channel. PENDING may cancel or expire; only a validated host grant activates a surface. Hidden is not detached; hidden rendering may throttle/suspend but process lifecycle remains normal. Switching to terminal does not imply the active foreground program has exited. Revoke and invalidate queued frames, pointer capture and focus before restoration. Host serializes transitions on its event loop; never let client frames obscure the recovery action or consume host shortcuts. Geometry/resize/DPI and epoch changes must reject stale input/frame mappings. Close/cancel of the host or origin handles all associated state without affecting unrelated sessions.

Preserve the actual PTY, VT state and scrollback, original shell, tab/pane layout, geometry and focus as appropriate; shell/activity and bounded history may legitimately evolve while hidden. No replacement shell, no commands injected to fake a restored prompt, no extra top-level window. Normal exit follows real job control. A host crash itself is not guaranteed to preserve PTYs.

## Authorization and wire contract

GAP is a working name for the generic upstream presentation contract; the final transport/API is not frozen. A host-created grant binds actual window/tab/pane lifetime and terminal/session/foreground identity, authenticated local peer, version, monotonic epoch, nonce, expiry and negotiated bounds. Socket ownership, environment variables, claimed PID, OSC and byte-stream metadata alone are not authorization. Validate peer credentials and actual origin/foreground relationship; design PID-reuse/race-safe checks and explicit operator authorization policy. No implicit remote authority. No host commands or file access via a presentation lease.

Define secure endpoint lifetime/permissions, framed bounded messages, negotiation, frame/scene limits, typed input, resize/DPI, focus, activation, suspend/resume, backpressure, cancellation/timeouts, version mismatch and denial/fallback before exposing IPC. Preserve host control plane under blocked/flooding clients. Keep the reference client independent of consumer assets; unsupported hosts remain terminal-only by default, separate window explicit.

src/attachment.rs currently implements trusted host-local Slot transitions and exact lease matching. It has no authenticated transport, window/channel manager, GUI integration or actual restoration. Linux OS randomness failure and epoch exhaustion fail closed. Do not expose offer() directly to client bytes.

## Acceptance experiments

Start a real split/tab workspace with distinct PTY/shell PID/cwd/env/history sentinels and another active workload. Launch a generic supported client from pane A. Record same top-level and origin IDs, zero extra windows, full-window drawable extent, native pixel/detail oracle, focus and input route, resize and actual shell preservation. Switch away and back without killing live clients; assert other panes/tabs/windows retain independent PTYs, history and focus. Normal exit, cancel, client crash, IPC loss, wrong-origin/forged/replayed/stale grants, old geometry/frame epochs, background requests, remote/unsupported launch, flood and hung consumer controls. Confirm actual prompt/process/scrollback restoration where appropriate. Test explicit standalone and terminal fallback. Run actual X11/Wayland and operator checks for claims; headless state transitions alone cannot prove window identity or restoration.
