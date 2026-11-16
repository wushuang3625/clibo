# Clibo Native

This file is included as 使用说明.md in the portable export.

## Build

The repository uses Rust 1.95.0, pinned by rust-toolchain.toml. Windows requires Visual Studio C++ Build Tools; macOS requires Xcode Command Line Tools.

~~~powershell
cargo run --manifest-path native/Cargo.toml
cargo fmt --check --manifest-path native/Cargo.toml
cargo test --locked --manifest-path native/Cargo.toml
cargo clippy --locked --manifest-path native/Cargo.toml -- -D warnings
cargo build --release --locked --manifest-path native/Cargo.toml
~~~

For a Windows portable export, run:

~~~powershell
npm run native:build
~~~

The exported files are written to output/native/:

~~~text
Clibo.exe
使用说明.md
SHA256.txt
~~~

## Data location

- Windows: %LOCALAPPDATA%\local.clibo.native\history.db
- macOS: ~/Library/Application Support/local.clibo.native/history.db

Set CLIBO_DATA_DIR to use an isolated data directory for tests or demos. Clipboard content and settings are stored in the local encrypted database; Clibo does not upload clipboard contents.

## Calculator

Type `=` in the clipboard search box to open the calculator. Under 最近复制, choose 插入, + 加, − 减, × 乘 or ÷ 除, then click recent copied numbers. The first number starts an empty calculation; further clicks apply the selected operation to the current result immediately. Switching operations continues from the current result and automatically groups the expression when needed. Repeated clicks count each time.

撤销上一步 reverses up to 100 recent number clicks. Editing or clearing the expression, loading a different expression, or reopening the calculator starts a new undo sequence. Division by zero and out-of-range results show a message and preserve the previous calculation. The selected click mode stays active during this app session. Enter confirms a calculation in history; Shift+Enter copies its full result.

## Platform status

The downloadable release targets Windows x64. macOS platform code and CI checks are included, but .app packaging, signing, and real-device validation are not complete.

## Launcher

On Windows, ordinary application, shortcut, file and URL launches use the documented `ShellExecuteW` API. Clibo no longer drives Explorer through `IShellDispatch2` COM automation, which avoids an extra shell-automation boundary that can hang on Explorer extensions or security filters. Launching still happens off the UI thread, and this does not guarantee that security software will allow a target or ignore the normal Clibo-to-target process relationship. Ctrl+Shift+Enter still uses the normal Windows administrator launch request.

The live desktop launch check lives separately in `tools/desktop-launch-check`, outside the main test executable. It builds a fixed helper, then checks direct EXE and shortcut launches using the same shell API as Clibo. It does not copy its own executable or assert that Explorer is the child parent. See that tool's README for build and run instructions. Security-software acceptance must be verified separately; a passing launch check does not establish that a detection is a false positive.

Chinese result names support full pinyin and initials: search `weixin`, `wei xin`, or `wx` for 微信; `app wx` limits results to applications. Matching is case-insensitive. Pinyin is generated locally using each character's default pronunciation; alternate polyphonic readings are not currently expanded. Application and file results display Windows shell icons, with enlarged icons on hover.

Press Alt+S for Clibo's native floating launcher. Search apps, files and browser bookmarks; use `app`, `file`, `bm`, `sys`, `g`, `b`, `bd`, or `= expression` prefixes. Arrow keys / Tab select, Enter opens, Ctrl+Enter opens the containing folder, and Esc hides the window. Use the gear button to manage custom entries and indexed folders. Change the hotkey in Clibo preferences if another app already uses Alt+S.

File indexing defaults to Desktop, Documents and Downloads, with bounded background scans and F5 refresh. Everything integration requires an existing Everything installation and the official es.exe on PATH. Browser bookmark discovery supports Chrome, Edge, Brave and Firefox on Windows. Shutdown and restart require confirmation in the UI. This is a native implementation inspired by search launchers; it does not bundle Flow Launcher or implement its plugin ecosystem.
