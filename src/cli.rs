use std::os::unix::fs::PermissionsExt;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Launch,
    Help,
    Version,
    Probe,
    Smoke,
}

pub const HELP: &str = "Gibby — powered by Gibson\nUsage: gibby [--help | --version | --probe | --smoke]\nDefault: open the reference terminal. --smoke: bounded PTY exit probe.";

pub fn parse(args: &[String]) -> Result<Command, &'static str> {
    match args {
        [] => Ok(Command::Launch),
        [arg] => match arg.as_str() {
            "-h" | "--help" => Ok(Command::Help),
            "-V" | "--version" => Ok(Command::Version),
            "--probe" => Ok(Command::Probe),
            "--smoke" => Ok(Command::Smoke),
            _ => Err("unknown argument"),
        },
        _ => Err("choose exactly one command"),
    }
}

pub fn shell_path(configured: Option<&str>) -> Result<String, String> {
    let value = configured.filter(|s| !s.is_empty()).unwrap_or("/bin/sh");
    let path = Path::new(value);
    let executable = path
        .metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    if !path.is_absolute() || !executable {
        return Err("configured shell must be an absolute executable file".into());
    }
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_launch() {
        assert_eq!(parse(&[]), Ok(Command::Launch));
    }

    #[test]
    fn commands_and_rejection() {
        assert_eq!(parse(&["--probe".into()]), Ok(Command::Probe));
        assert_eq!(parse(&["--smoke".into()]), Ok(Command::Smoke));
        assert_eq!(parse(&["--version".into()]), Ok(Command::Version));
        assert_eq!(parse(&["--help".into()]), Ok(Command::Help));
        assert!(parse(&["--bad".into()]).is_err());
        assert!(parse(&["--smoke".into(), "--probe".into()]).is_err());
    }

    #[test]
    fn shell_selection() {
        assert_eq!(shell_path(Some("/bin/sh")).unwrap(), "/bin/sh");
        assert_eq!(shell_path(None).unwrap(), "/bin/sh");
        assert!(shell_path(Some("sh")).is_err());
        assert!(shell_path(Some("/")).is_err());
    }
}
