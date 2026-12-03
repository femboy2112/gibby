# Security and privacy boundary

Engineering bootstrap only, not qualified for hostile terminal output or daily-driver use. Do not run as root. The reference host opens a configured local shell; no AI, socket server, privileged action route, telemetry or automatic installation is implemented.

Treat shell/remote output, OSC, ANSI, URLs, clipboard and native scene inputs as untrusted. Audit VTE's exact behavior for the selected version; do not connect terminal escape sequences to process execution, native attachment, host privileges or implicit clipboard writes. Explicit user copy/paste remains local. Bound parser and IPC resources, validate peer and foreground session, reject stale/cross-tab input, preserve visible host cancel and independently enforce action policy.

Do not log shell contents, environment values, private paths, sensitive clipboard data, or real consumer assets to public CI. Report vulnerabilities through a private maintainer channel if available; do not publish live exploit details or secrets. Production security review and adversarial tests are release gates.
