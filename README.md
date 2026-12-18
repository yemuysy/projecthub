# ProjectHub · Project workspace

English · [简体中文](README.zh-CN.md)

See local and WSL Git projects in one window.

<!-- gallery -->

[Download](https://github.com/yemuysy/projecthub/releases/latest) · [All releases](https://github.com/yemuysy/projecthub/releases)

[![CI](https://github.com/yemuysy/projecthub/actions/workflows/check.yml/badge.svg)](https://github.com/yemuysy/projecthub/actions) [![Release](https://img.shields.io/github/v/release/yemuysy/projecthub)](https://github.com/yemuysy/projecthub/releases) [![MIT](https://img.shields.io/badge/license-MIT-25805f)](LICENSE)

![Projects and branches](docs/screenshots/en/overview.png)

App interface shown with sample data.

## Recent commits and working tree changes

![Recent commits and working tree changes](docs/screenshots/en/detail.png)

<!-- /gallery -->

## Getting started

Add a trusted Git root. On Windows, Import WSL starts Ubuntu and scans for .git files or folders up to four levels under /root/workspace. Refresh marks stopped Ubuntu projects as offline. Removing an entry keeps the repository.

Review branches, stack, up to 100 status lines and seven recent commits. Terminal and editor shortcuts require installed apps such as Windows Terminal and VSCodium. Use trusted projects only. Git can run configured filters.

Check builds & releases sends the repository slug to the public GitHub API for the latest Actions status and release tag. Standard github.com HTTPS and SSH origins only. No tokens are used. Private repositories and rate limits may prevent access. Local status works offline. Requires Git and curl.

## Data and build

Settings live in ProjectHub/settings.json under local application data. The sidebar remembers your language. Use Ctrl or Command + F to search.

Install stable Rust, Tauri 2 platform prerequisites and Node.js. Windows needs WebView2 and Linux needs WebKitGTK 4.1.

    node tests/messages.cjs
    node scripts/check.cjs
    cargo test --locked --no-default-features
    cargo build --locked --release

[MIT](LICENSE)

## Updates and recovery

Open **Version & updates** in the sidebar to check stable releases on demand. The Windows x64 portable updater checks the archive against the SHA-256 digest published by GitHub. The digest is not a code signature. Finish active tasks, close the app, check the destination and type YES to replace the executable. Extract a full release separately when dependencies change.

The previous executable is kept under Versions. Select Restore previous in the version dialog. If startup fails, exit all instances, save the current executable separately and copy the desired version back under its original filename. Rollback covers the main binary only. User files and settings are separate. No rollback exists on a fresh install.

Main branch builds produce test packages. Push a matching vX.Y.Z tag to publish after required checks pass. Windows packages are unsigned. macOS packages use ad hoc signing without notarization.
