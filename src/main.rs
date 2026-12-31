use std::env;
use std::io::{self, BufRead, Write};
use std::process::Command;

const INTRO: &str = "CCM - 支持 cmd / powershell / pwsh / bash / 67";
const PROMPT: &str = "CCM> ";
const SACRED_NUMBER: &str = "67";
const HELP: &str = "\
CCM - 支持 cmd / powershell / pwsh / bash / 67

指令:
  cmd         启动 cmd 并等待其退出
  powershell  启动 Windows PowerShell 5.1 并等待其退出
  pwsh        启动 PowerShell 7 并等待其退出
  bash        启动 bash 并等待其退出
  67          输出一行 67

选项:
  --67        直接输出 67 后退出
  --help      显示本帮助并退出
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShellKind {
    Cmd,
    PowerShell,
    Pwsh,
    Bash,
}

impl ShellKind {
    fn program(self) -> &'static str {
        match self {
            Self::Cmd => "cmd",
            Self::PowerShell => "powershell",
            Self::Pwsh => "pwsh",
            Self::Bash => "bash",
        }
    }

    fn missing_message(self) -> Option<&'static str> {
        match self {
            Self::Pwsh => Some("未找到 pwsh"),
            Self::Bash => Some("未找到 bash"),
            Self::Cmd | Self::PowerShell => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Continue,
    Output(&'static str),
    Shell(ShellKind),
}

/// 分发一行已去除首尾空白（trim）的输入。
fn dispatch(input: &str) -> io::Result<Action> {
    match input {
        "" => Ok(Action::Continue),
        "67" => Ok(Action::Output(SACRED_NUMBER)),
        "cmd" => Ok(Action::Shell(ShellKind::Cmd)),
        "powershell" => Ok(Action::Shell(ShellKind::PowerShell)),
        "pwsh" => Ok(Action::Shell(ShellKind::Pwsh)),
        "bash" => Ok(Action::Shell(ShellKind::Bash)),
        unknown => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("未知指令: {unknown} (可用: cmd powershell pwsh bash 67)"),
        )),
    }
}

fn write_stdout(text: &str) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    stdout.write_all(text.as_bytes())?;
    stdout.flush()
}

fn write_stdout_line(text: &str) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{text}")?;
    stdout.flush()
}

fn report(message: &str) -> io::Result<()> {
    let mut stderr = io::stderr().lock();
    writeln!(stderr, "{message}")?;
    stderr.flush()
}

fn shell_command(shell: ShellKind) -> Command {
    let mut command = Command::new(shell.program());
    command.env("CCM_SACRED_NUMBER", SACRED_NUMBER);
    command
}

fn launch_error_message(shell: ShellKind, error: &io::Error) -> String {
    match (shell.missing_message(), error.kind()) {
        (Some(missing), io::ErrorKind::NotFound) => missing.to_string(),
        _ => format!("无法启动 {}: {error}", shell.program()),
    }
}

/// 启动 shell（注入 CCM_SACRED_NUMBER）并等待其退出。
/// 启动失败时打印错误并返回 Ok(())，以便回到提示符。
fn run_shell(shell: ShellKind) -> io::Result<()> {
    match shell_command(shell).status() {
        Ok(_) => Ok(()),
        Err(error) => report(&launch_error_message(shell, &error)),
    }
}

fn run_interactive() -> io::Result<()> {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut stdout = io::stdout().lock();

    writeln!(stdout, "{INTRO}")?;

    loop {
        write!(stdout, "{PROMPT}")?;
        stdout.flush()?;

        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            break;
        }

        match dispatch(line.trim()) {
            Ok(Action::Continue) => {}
            Ok(Action::Output(text)) => {
                writeln!(stdout, "{text}")?;
                stdout.flush()?;
            }
            Ok(Action::Shell(shell)) => run_shell(shell)?,
            Err(error) => report(&error.to_string())?,
        }
    }

    Ok(())
}

fn invalid_argument(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn run() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let flag = match args.next() {
        Some(flag) => flag,
        None => return run_interactive(),
    };

    if args.next().is_some() {
        return Err(invalid_argument(
            "参数错误: 仅支持 --67 或 --help".to_string(),
        ));
    }

    match flag.to_str() {
        Some("--67") => write_stdout_line(SACRED_NUMBER),
        Some("--help") => write_stdout(HELP),
        _ => Err(invalid_argument(format!(
            "未知参数: {} (可用: --67 --help)",
            flag.to_string_lossy()
        ))),
    }
}

fn main() -> io::Result<()> {
    run()
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::{dispatch, launch_error_message, shell_command, Action, ShellKind, SACRED_NUMBER};

    fn outcome(input: &str) -> Result<Action, String> {
        dispatch(input).map_err(|error| error.to_string())
    }

    #[test]
    fn dispatch_67_returns_output_67() {
        assert_eq!(outcome("67"), Ok(Action::Output("67")));
    }

    #[test]
    fn dispatch_unknown_returns_error_message() {
        assert_eq!(
            outcome("xxx"),
            Err("未知指令: xxx (可用: cmd powershell pwsh bash 67)".to_string())
        );
    }

    #[test]
    fn dispatch_empty_returns_continue() {
        assert_eq!(outcome(""), Ok(Action::Continue));
    }

    #[test]
    fn dispatch_maps_every_shell_command() {
        assert_eq!(outcome("cmd"), Ok(Action::Shell(ShellKind::Cmd)));
        assert_eq!(
            outcome("powershell"),
            Ok(Action::Shell(ShellKind::PowerShell))
        );
        assert_eq!(outcome("pwsh"), Ok(Action::Shell(ShellKind::Pwsh)));
        assert_eq!(outcome("bash"), Ok(Action::Shell(ShellKind::Bash)));
    }

    #[test]
    fn dispatch_is_case_sensitive() {
        assert_eq!(
            outcome("CMD"),
            Err("未知指令: CMD (可用: cmd powershell pwsh bash 67)".to_string())
        );
        assert_eq!(
            outcome("PowerShell"),
            Err("未知指令: PowerShell (可用: cmd powershell pwsh bash 67)".to_string())
        );
    }

    #[test]
    fn shell_commands_inject_sacred_number() {
        for shell in [
            ShellKind::Cmd,
            ShellKind::PowerShell,
            ShellKind::Pwsh,
            ShellKind::Bash,
        ] {
            let command = shell_command(shell);
            let program = command.get_program().to_string_lossy().into_owned();
            let envs: Vec<(String, Option<String>)> = command
                .get_envs()
                .map(|(key, value)| {
                    (
                        key.to_string_lossy().into_owned(),
                        value.map(|value| value.to_string_lossy().into_owned()),
                    )
                })
                .collect();

            assert_eq!(program, shell.program());
            assert!(envs.iter().any(|(key, value)| key == "CCM_SACRED_NUMBER"
                && value.as_deref() == Some(SACRED_NUMBER)));
        }
    }

    #[test]
    fn launch_errors_use_the_required_messages() {
        let not_found = || io::Error::new(io::ErrorKind::NotFound, "missing");
        assert_eq!(
            launch_error_message(ShellKind::Pwsh, &not_found()),
            "未找到 pwsh"
        );
        assert_eq!(
            launch_error_message(ShellKind::Bash, &not_found()),
            "未找到 bash"
        );
        assert!(launch_error_message(ShellKind::Cmd, &not_found()).starts_with("无法启动 cmd: "));
        assert!(launch_error_message(ShellKind::PowerShell, &not_found())
            .starts_with("无法启动 powershell: "));

        let denied = || io::Error::new(io::ErrorKind::PermissionDenied, "denied");
        assert!(launch_error_message(ShellKind::Pwsh, &denied()).starts_with("无法启动 pwsh: "));
        assert!(launch_error_message(ShellKind::Bash, &denied()).starts_with("无法启动 bash: "));
    }
}
