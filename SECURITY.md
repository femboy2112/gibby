# Security and privacy boundary

Engineering bootstrap, not qualified for hostile terminal output or daily-driver use. Do not run as root. Rust reference host opens the configured local shell; no AI, socket server, privileged action route, telemetry or automatic installation implemented.

Treat shell/remote output, OSC, ANSI, URLs, clipboard and native scenes as untrusted. Audit exact VTE version behavior; never connect terminal escape sequences to process execution, attachment, host privileges or implicit clipboard writes. Bound parser and IPC resources; validate peer and foreground session; reject stale/cross-tab input; preserve visible host cancel and enforce host policy independently. Rust Slot model is not IPC authentication. Existing reference Python source is historical and not shipped.

Do not log private shell contents, environment values, clipboard data or real consumer assets to public CI. Report vulnerabilities privately if a maintainer channel is available; no live exploit details or secrets. Production security and adversarial tests are release gates.
