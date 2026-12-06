# Pleco

```
                     .
                    /|\
                   / | \
                  /  |  \
     ____________/   |   \______
    /                           \
   /  ___                        \
  |  / o \   ___                  |\
  |  \___/  /   \   P L E C O     | >
   \       |     |                |/
    \       \___/          ______/
     \____________________/
      \_____/
     (_______)   ← 吸盘嘴，专啃垃圾
```

> 清道夫鱼（Pleco），水族箱里的清洁工。这个工具也一样——专啃你磁盘里的缓存和垃圾。

**Pleco** 是一个用 Rust 编写的 macOS / Linux 终端清理工具（TUI），像清道夫鱼一样安静地清理系统垃圾。

## 功能

- **分析页**：磁盘容量总览、Home 目录占用排行（占比条）、大文件 Top 10（>100 MB）
- **清理页**：可勾选的清理项列表，后台扫描各项大小，实时进度条
- **预览模式**：默认只统计不删除（dry-run），确认无误后再真实清理
- **7 套内置主题**：Dark / Light / Dracula / Nord / Gruvbox / Catppuccin (Mocha) / ANSI-16 兼容，`t` 键实时预览切换，自动保存
- **平台逻辑分离**：macOS 与 Linux 清理项各自独立实现，编译期选择

## 安全设计

- 白名单删除：只触碰明确列出的缓存目录，绝不删除目录本身
- 默认跳过 24 小时内修改过的文件
- 不跟随符号链接
- 单文件失败只记录、不中断；`Esc` 可随时取消
- sudo 项（apt/dnf/pacman/journal）默认不勾选，需显式开启

## 安装

**Homebrew（macOS / Linuxbrew）**：

```bash
brew tap c0ptr/pleco https://github.com/c0ptr/Pleco
brew install c0ptr/pleco/pleco
```

**从源码构建**：

```bash
git clone https://github.com/c0ptr/Pleco.git
cd Pleco
cargo build --release
./target/release/pleco
```

需要 Rust 1.75+。macOS 上也可以双击 `pleco.command` 启动。

## 使用

| 按键 | 功能 |
|---|---|
| `1` / `2` / `Tab` | 切换 分析 / 清理 页 |
| `↑↓` / `j` `k` | 移动光标 |
| `Space` | 勾选 / 取消清理项 |
| `a` | 全选安全项 |
| `Enter` | 执行清理（弹确认框） |
| `d` | 切换预览 / 真实删除 |
| `r` | 重新扫描 |
| `t` | 选择主题 |
| `?` | 帮助 |
| `Esc` | 关闭弹窗 / 取消清理 |
| `q` / `Ctrl+C` | 退出 |

命令行参数：`pleco --theme <名称>`、`--help`、`--version`。

## 清理项

**macOS**：用户缓存、用户日志、废纸篓、Xcode DerivedData、Xcode DeviceSupport、Homebrew 缓存、npm / pip / Cargo 缓存

**Linux**：用户缓存、回收站、/tmp 陈旧文件（仅本人文件且 7 天未访问）、apt / dnf / pacman 缓存（sudo）、journal 日志收缩（sudo）、npm / pip / Cargo 缓存

## 配置

`~/.config/pleco/config.toml`：

```toml
theme = "Catppuccin"
dry_run = true
skip_recent_hours = 24
```

## 开发

```bash
cargo test                              # 单元测试 + 无头 TUI 集成测试
cargo check --target x86_64-unknown-linux-gnu   # Linux 交叉检查
```

## 作者

**c0ptr** · <https://github.com/c0ptr/Pleco>