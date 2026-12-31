use std::io::{self, Write};
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ccm");
const INTRO: &str = "CCM - 支持 cmd / powershell / pwsh / bash / 67";

fn run_with_input(input: &str) -> io::Result<Output> {
    let mut child = Command::new(BIN)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| io::Error::new(io::ErrorKind::BrokenPipe, "子进程标准输入不可用"))?;
    stdin.write_all(input.as_bytes())?;
    drop(stdin);

    child.wait_with_output()
}

#[test]
fn flag_67_prints_67() -> io::Result<()> {
    let output = Command::new(BIN).arg("--67").output()?;

    assert!(output.status.success(), "退出状态异常: {}", output.status);
    assert_eq!(output.stdout, b"67\n");
    assert!(output.stderr.is_empty());
    Ok(())
}

#[test]
fn help_lists_all_commands() -> io::Result<()> {
    let output = Command::new(BIN).arg("--help").output()?;

    assert!(output.status.success(), "退出状态异常: {}", output.status);
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with(INTRO));
    for command in ["cmd", "powershell", "pwsh", "bash", "67"] {
        let listed = stdout
            .lines()
            .any(|line| line.trim_start().starts_with(command));
        assert!(listed, "帮助中缺少指令: {command}");
    }
    Ok(())
}

#[test]
fn repl_prints_67_ignores_blank_and_reports_unknown_to_stderr() -> io::Result<()> {
    let output = run_with_input("  67  \n\nxxx\n")?;

    assert!(output.status.success(), "退出状态异常: {}", output.status);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{INTRO}\nCCM> 67\nCCM> CCM> CCM> ")
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "未知指令: xxx (可用: cmd powershell pwsh bash 67)\n"
    );
    Ok(())
}
