//! 内置主题。所有 UI 渲染只从这里取色，不硬编码颜色。

use ratatui::style::Color;

#[derive(Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub bg: Color,
    pub fg: Color,
    pub accent: Color,
    pub muted: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

pub const THEMES: &[Theme] = &[
    Theme {
        name: "Dark",
        bg: rgb(22, 22, 30),
        fg: rgb(229, 229, 229),
        accent: rgb(50, 240, 140),
        muted: rgb(161, 161, 170),
        success: rgb(29, 201, 129),
        warning: rgb(239, 170, 23),
        danger: rgb(232, 70, 58),
    },
    Theme {
        name: "Light",
        bg: rgb(247, 247, 248),
        fg: rgb(23, 23, 23),
        accent: rgb(2, 116, 59),
        muted: rgb(82, 82, 91),
        success: rgb(15, 157, 99),
        warning: rgb(183, 121, 31),
        danger: rgb(214, 69, 69),
    },
    Theme {
        name: "Dracula",
        bg: rgb(40, 42, 54),
        fg: rgb(248, 248, 242),
        accent: rgb(189, 147, 249),
        muted: rgb(98, 114, 164),
        success: rgb(80, 250, 123),
        warning: rgb(241, 250, 140),
        danger: rgb(255, 85, 85),
    },
    Theme {
        name: "Nord",
        bg: rgb(46, 52, 64),
        fg: rgb(236, 239, 244),
        accent: rgb(136, 192, 208),
        muted: rgb(123, 136, 161),
        success: rgb(163, 190, 140),
        warning: rgb(235, 203, 139),
        danger: rgb(191, 97, 106),
    },
    Theme {
        name: "Gruvbox",
        bg: rgb(40, 40, 40),
        fg: rgb(235, 219, 178),
        accent: rgb(250, 189, 47),
        muted: rgb(146, 131, 116),
        success: rgb(184, 187, 38),
        warning: rgb(254, 128, 25),
        danger: rgb(251, 73, 52),
    },
    Theme {
        name: "Catppuccin",
        bg: rgb(30, 30, 46),
        fg: rgb(205, 214, 244),
        accent: rgb(203, 166, 247),
        muted: rgb(108, 112, 134),
        success: rgb(166, 227, 161),
        warning: rgb(249, 226, 175),
        danger: rgb(243, 139, 168),
    },
    // 兼容模式：只用终端基础 16 色，跟随终端自身配色（SSH / 老终端）
    Theme {
        name: "ANSI-16",
        bg: Color::Reset,
        fg: Color::Reset,
        accent: Color::Cyan,
        muted: Color::DarkGray,
        success: Color::Green,
        warning: Color::Yellow,
        danger: Color::Red,
    },
];

pub fn find(name: &str) -> Option<usize> {
    THEMES.iter().position(|t| t.name.eq_ignore_ascii_case(name))
}