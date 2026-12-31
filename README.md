# CCM

> CCM：一个终端，四个宇宙，一个数字。

CCM 是一个极简的 Rust 命令行工具：在一个提示符里按需启动 `cmd`、Windows PowerShell 5.1、PowerShell 7 或 `bash`，并为每个 shell 注入 `CCM_SACRED_NUMBER=67`；也可以直接输入 `67`。

- 单文件实现（[src/main.rs](src/main.rs)），只使用 Rust 标准库，零第三方依赖
- 指令区分大小写
- 启动 shell 失败不会退出或崩溃，而是打印错误并回到 `CCM> ` 提示符

## 指令

| 指令 | 行为 |
| --- | --- |
| `cmd` | 启动 `cmd` 并等待其退出 |
| `powershell` | 启动 Windows PowerShell 5.1 并等待其退出 |
| `pwsh` | 启动 PowerShell 7 并等待其退出；未安装时提示 `未找到 pwsh` |
| `bash` | 启动 `bash` 并等待其退出；未找到时提示 `未找到 bash` |
| `67` | 输出一行 `67` |
| 空行 | 不做任何事，继续显示提示符 |
| 其他 | 输出 `未知指令: xxx (可用: cmd powershell pwsh bash 67)` |

输入在匹配前会去掉首尾空白；指令本身区分大小写（例如 `CMD` 不是有效指令）。错误信息（未知指令、启动失败、未找到 shell）输出到 stderr。

## 选项

| 选项 | 行为 |
| --- | --- |
| `--67` | 直接输出 `67` 后退出（退出码 0） |
| `--help` | 打印指令与选项说明后退出（退出码 0） |

启动任一 shell 时，CCM 都会注入环境变量 `CCM_SACRED_NUMBER=67`。

## 环境要求

- 主要面向 Windows（`cmd` 与 Windows PowerShell 5.1 为系统组件）
- 使用 `pwsh` 需另行安装 PowerShell 7；使用 `bash` 需系统可找到可用的 bash
- 从源码构建需要 Rust 工具链（edition 2021）

## 构建与运行

```powershell
cargo build --release
.\target\release\ccm.exe
```

命令行选项示例：

```powershell
.\target\release\ccm.exe --67
.\target\release\ccm.exe --help
```

交互运行示例：

```text
CCM - 支持 cmd / powershell / pwsh / bash / 67
CCM> 67
67
CCM> 
```

## 测试

```powershell
cargo test
```

共有 10 个测试：7 个单元测试覆盖指令分发、大小写敏感、环境变量注入与错误文案映射；3 个集成测试通过 `std::process::Command` 调用编译后的程序，覆盖 `--67`、`--help` 与基本交互行为。

## 项目结构

```text
ccm/
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── LICENSE
├── README.md
├── src/
│   └── main.rs
└── tests/
    └── cli.rs
```

`target/` 与 `dist/` 为本地构建 / 打包输出，不纳入版本控制。

## 许可证

[MIT](LICENSE) © 2026 CCM Contributors
