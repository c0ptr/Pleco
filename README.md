# Pleco

English | [简体中文](README.zh-CN.md)

```
         ▄███▄
     ▄▄▄██▀ ▀██▄▄▄    ▄█
   ▄██▀▄  ▀▀  ▄▀██▄ ▄██▀
   ▀█████████████████▀
     ▀███▀
       └─ PLECO · eats your junk
```

> The pleco (suckermouth catfish) is the cleanup crew of an aquarium. This tool does the same job — quietly eating the caches and junk off your disk.

**Pleco** is a terminal cleaner (TUI) for macOS / Linux written in Rust. It nibbles away system junk like a pleco cleaning a tank.

## Features

- **Splash screen**: PLECO ASCII banner with live scan progress on startup; press any key to enter
- **Analyze tab**: disk usage overview, home directory ranking with proportion bars, top 10 large files (>100 MB)
- **Cleanup dashboard**: cumulative freed space, clean count, last-clean time, and a braille sparkline of the last 8 real cleans
- **Clean tab**: checkable cleanup targets, background size scanning, live progress bar
- **Preview mode**: dry-run by default — count only, delete nothing until you confirm
- **Cleanup history**: every real clean is appended to `~/.local/share/pleco/history.jsonl`; dry-runs are never counted
- **7 built-in themes**: Dark / Light / Dracula / Nord / Gruvbox / Catppuccin (Mocha) / ANSI-16 fallback; live preview with `t`, auto-saved
- **Separate platform logic**: macOS and Linux cleanup targets are implemented independently and selected at compile time

## Safety

- Whitelist deletion: only touches explicitly listed cache directories, never removes the directories themselves
- Skips files modified within the last 24 hours by default
- Never follows symlinks
- Per-file failures are logged, not fatal; `Esc` cancels at any time
- sudo targets (apt/dnf/pacman/journal) are unchecked by default and must be enabled explicitly

## Install

**Homebrew (macOS / Linuxbrew)**:

```bash
brew tap c0ptr/pleco https://github.com/c0ptr/Pleco
brew install c0ptr/pleco/pleco
```

**Build from source**:

```bash
git clone https://github.com/c0ptr/Pleco.git
cd Pleco
cargo build --release
./target/release/pleco
```

Requires Rust 1.75+. On macOS you can also double-click `pleco.command` to launch.

## Usage

On startup a splash screen shows the scan progress — press any key to enter the main interface.

| Key | Action |
|---|---|
| `1` / `2` / `Tab` | Switch Analyze / Clean tab |
| `↑↓` / `j` `k` | Move cursor |
| `Space` | Toggle a cleanup target |
| `a` | Select all safe targets |
| `Enter` | Run cleanup (confirmation dialog) |
| `d` | Toggle preview / real deletion |
| `r` | Rescan |
| `t` | Theme picker |
| `?` | Help |
| `Esc` | Close dialog / cancel cleanup |
| `q` / `Ctrl+C` | Quit |

CLI flags: `pleco --theme <name>`, `--help`, `--version`.

## Cleanup targets

**macOS**: user caches, user logs, Trash, Xcode DerivedData, Xcode DeviceSupport, Homebrew cache, npm / pip / Cargo caches

**Linux**: user caches, trash, stale /tmp files (own files, untouched for 7 days), apt / dnf / pacman caches (sudo), journal log vacuum (sudo), npm / pip / Cargo caches

## Configuration

`~/.config/pleco/config.toml`:

```toml
theme = "Catppuccin"
dry_run = true
skip_recent_hours = 24
```

Cleanup history lives in `~/.local/share/pleco/history.jsonl` (one JSON record per line).

## Development

```bash
cargo test                                      # unit tests + headless TUI integration tests
cargo check --target x86_64-unknown-linux-gnu   # Linux cross-check
```

## Author

**c0ptr** · <https://github.com/c0ptr/Pleco>
