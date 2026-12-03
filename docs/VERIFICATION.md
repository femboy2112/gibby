# Verification ledger

## Historical Python reference — observed
Exact commit `7ef1393dcb6ae2093f8c5197914f0646507a1da8`, GitHub Actions [47226765089](https://github.com/femboy2112/gibby/actions/runs/47226765089): 13 headless tests passed; GTK 3.24/VTE 0.76 probe; Xvfb real PTY child exit=23 expected=23. The code is archived under reference/python. This is baseline evidence, not evidence of the Rust port.

## Rust bootstrap — candidate
Owner selected Rust. Direct LibGibson v0.9.2 pin `dd1bac021db19b5e5077b395a59d3be17f958ce9`, Rust desktop feature backed by GTK4/VTE Rust bindings. Headless CLI, lifecycle, stale/forged/cross-tab/epoch tests and actual Gibson pixel-plane oracle authored. GTK4 smoke uses a real child, checks both stdin/stdout are terminals and exit 23. Consult exact-head Rust CI; no execution claim from authorship.

Local author environment: no cargo/rustc or GTK4/VTE development packages. Hosted CI is the executable probe; capture actual outcomes before claiming qualification. Cargo.lock not yet generated/committed. Rust 1.85 is a candidate floor until tests pass.

Still unimplemented/unverified: full LibGibson native compositor, authenticated IPC, same-window attachment and shell restore, physical desktop/Wayland/MATE, terminal compatibility matrix, memory and latency, production security, daily-driver acceptance. A window smoke under Xvfb is not a physical display acceptance or job-control qualification.
