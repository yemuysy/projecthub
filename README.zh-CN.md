# ProjectHub · 项目管理中心

简体中文 · [English](README.md)

从一个窗口查看本机和 WSL 中的 Git 项目。

<!-- gallery -->

[下载成品](https://github.com/yemuysy/projecthub/releases/latest) · [全部版本](https://github.com/yemuysy/projecthub/releases)

[![CI](https://github.com/yemuysy/projecthub/actions/workflows/check.yml/badge.svg)](https://github.com/yemuysy/projecthub/actions) [![Release](https://img.shields.io/github/v/release/yemuysy/projecthub)](https://github.com/yemuysy/projecthub/releases) [![MIT](https://img.shields.io/badge/license-MIT-25805f)](LICENSE)

![项目列表与分支状态](docs/screenshots/zh-CN/overview.png)

桌面界面使用示例数据。

## 查看最近提交和文件变化

![查看最近提交和文件变化](docs/screenshots/zh-CN/detail.png)

<!-- /gallery -->

## 开始使用

添加可信 Git 根目录。Windows 可点“导入 WSL”启动 Ubuntu，扫描 /root/workspace 下深度不超过 4 的 .git 目录和文件。刷新时如 Ubuntu 已停止，会显示停止状态。移除仅清除列表记录。

查看分支、技术栈、前 100 行改动和最近 7 次提交。打开文件夹、终端或编辑器需安装相应程序，如 Windows Terminal 和 VSCodium。仅读取可信项目，Git 可能使用仓库配置的过滤器。

点“检查构建与发布”会把 GitHub 仓库名发送给公开 API，读取最近一次 Actions 状态和发布标签。仅支持 github.com 的标准 HTTPS 或 SSH origin。无令牌，私有仓库和超出限额时可能失败。离线仍可查看本地状态。需要 Git 和 curl。

## 数据和构建

配置保存在系统本地应用数据目录的 ProjectHub/settings.json。侧栏可切换并记住语言。Ctrl 或 Command + F 搜索。

开发需要 Rust stable、Tauri 2 系统依赖和 Node.js。Windows 需要 WebView2，Linux 需要 WebKitGTK 4.1。

    node tests/messages.cjs
    node scripts/check.cjs
    cargo test --locked --no-default-features
    cargo build --locked --release

[MIT](LICENSE)

## 版本、下载与恢复

点击侧栏的“版本与更新”，按需访问 GitHub 稳定版。Windows x64 便携版可以启动版本管理窗口。确认路径，完成任务并退出应用，输入 YES 后才更换主程序。下载包使用 GitHub 发布附件提供的 SHA-256 核验。摘要检查不等于代码签名。若第三方依赖变化，请单独解压完整包。

上次的可执行文件会保留在 Versions 目录。可在版本窗口选择回退。如果程序无法启动，先退出所有实例，把当前主程序另存，再将 Versions 下所需的文件复制回应用目录并恢复原文件名。此回退仅覆盖主程序，不迁移或恢复用户数据。首次安装没有旧版本。

主分支运行打包检查。推送与源码版本匹配的 vX.Y.Z 标签，所有必需平台测试、构建成功后自动发布正式附件。Windows 程序未签名，macOS 使用临时签名且未经公证。
