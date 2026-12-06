//! Pleco 库入口：供二进制与集成测试共用。

#[cfg(not(unix))]
compile_error!("Pleco 仅支持 macOS 与 Linux");

pub mod analyzer;
pub mod app;
pub mod cleaner;
pub mod config;
pub mod event;
pub mod history;
pub mod theme;
pub mod ui;
pub mod util;