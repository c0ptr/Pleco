#!/bin/zsh
# 双击或 `open pleco.command` 在终端中运行 Pleco
cd "$(dirname "$0")"
exec ./target/release/pleco "$@"