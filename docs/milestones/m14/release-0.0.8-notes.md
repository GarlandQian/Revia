# Revia 0.0.8

本次补丁修复了 Windows 上关闭内置终端后应用卡住，以及有效仓库被误报为普通目录的问题。

## Windows 修复

- 内置 PowerShell 运行时关闭 Revia，选择结束终端后，应用现在可以一次退出。选择取消会回到原窗口，终端仍可继续使用。
- 添加仓库时，如果 Git 因目录所有者不同而拒绝访问，Revia 会显示 Git 的具体原因（`dubious ownership`）。普通文件夹仍会提示它不是 Git 仓库。
- 如果关闭窗口确实失败，对话框会显示错误并提供重试。

## 下载

- Windows x64 安装版使用 `Revia-0.0.8-windows-x64-setup.exe`。
- Windows x64 便携版可下载 `Revia-0.0.8-windows-x64-portable.zip`，解压后运行 `Revia/Revia.exe`，也可下载单文件 `portable.exe`。请放在可写目录中。
- macOS Apple Silicon 使用 `Revia-0.0.8-macos-arm64.dmg`。两个平台均需要系统 Git。下载文件可用附件中的平台 SHA256 清单核对。
