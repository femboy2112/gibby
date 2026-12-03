#![forbid(unsafe_code)]

use gibby::cli::{parse, Command, HELP};
use gibby::graphics::{brand_plane, packed_rgb};

#[cfg(feature = "desktop")]
mod desktop;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match parse(&args) {
        Ok(Command::Help) => {
            println!("{HELP}");
            0
        }
        Ok(Command::Version) => {
            println!("gibby {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Ok(Command::Probe) => {
            let plane = brand_plane();
            let bytes = packed_rgb(&plane);
            println!(
                "Gibby {} | Rust | LibGibson v0.9.2 raster {}x{} ({} bytes) | desktop={} | native attachment unavailable",
                env!("CARGO_PKG_VERSION"),
                plane.width(),
                plane.height(),
                bytes.len(),
                cfg!(feature = "desktop"),
            );
            0
        }
        Ok(Command::Launch) => launch(false),
        Ok(Command::Smoke) => launch(true),
        Err(e) => {
            eprintln!("{e}\n{HELP}");
            2
        }
    };
    std::process::exit(code);
}

#[cfg(feature = "desktop")]
fn launch(smoke: bool) -> i32 {
    match desktop::run(smoke) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("Gibby: {e}");
            1
        }
    }
}

#[cfg(not(feature = "desktop"))]
fn launch(_: bool) -> i32 {
    eprintln!("This is a headless build; enable the desktop feature.");
    2
}
