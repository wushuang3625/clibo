# Windows 桌面启动验证

这是独立的开发验证工具，不打包进 Clibo，也不参与主程序的单元测试。它直接复用 Clibo 的标准 `ShellExecuteW` 启动实现，检查 EXE 和带中文、空格路径的快捷方式是否能正常启动。

辅助程序是单独编译的固定 `clibo-launch-probe.exe`，只报告自身进程 ID 并等待验证结束。验证工具读取父进程信息；整个流程不复制自身、不修改安全软件设置、不操作用户剪贴板、不联网。

在交互式 Windows 桌面会话中执行：

```powershell
cargo build --offline --locked --manifest-path native/tools/desktop-launch-check/Cargo.toml --bins
& .\native\tools\desktop-launch-check\target\debug\clibo-desktop-check.exe
```

两项检查都应输出 `PASS`，并报告被启动辅助程序的父进程 ID。进程或目标启动失败时返回非零退出码。父进程信息只用于记录启动链，不能单独证明安全软件的误报或恶意归因。若安全软件拦截，请保留告警并停止执行，不反复更换程序来尝试绕过拦截。

此工具只能验证启动行为，不能证明 QVM 检测是误报，也不能保证修改后的主测试程序不再触发检测。误报结论应由安全软件厂商的样本分析确认。
