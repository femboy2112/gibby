use std::process::Command;

#[test]
fn help_version_and_probe_work_without_display() {
    let binary = env!("CARGO_BIN_EXE_gibby");
    for (arg, expected) in [
        ("--help", "Usage: gibby"),
        ("--version", concat!("gibby ", env!("CARGO_PKG_VERSION"))),
        ("--probe", "LibGibson v0.9.2 raster 96x64 (18432 bytes)"),
    ] {
        let output = Command::new(binary)
            .arg(arg)
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .output()
            .unwrap();
        assert!(output.status.success(), "{arg}: {output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains(expected));
    }
}

#[test]
fn invalid_arg_is_not_a_gui_launch() {
    let output = Command::new(env!("CARGO_BIN_EXE_gibby"))
        .arg("--unknown")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}
