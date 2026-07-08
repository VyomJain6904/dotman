/// Color themes for linset TUI.
///
/// 5 themes: Tokyo Night (default), Catppuccin Mocha, Gruvbox Dark, Nord, Dracula.
/// Each theme provides a complete color palette for all UI elements.

use ratatui::style::Color;

/// All available themes, indexed for cycling with t/T keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    TokyoNight,
    CatppuccinMocha,
    GruvboxDark,
    Nord,
    Dracula,
}

const THEMES: [Theme; 5] = [
    Theme::TokyoNight,
    Theme::CatppuccinMocha,
    Theme::GruvboxDark,
    Theme::Nord,
    Theme::Dracula,
];

impl Default for Theme {
    fn default() -> Self {
        Theme::TokyoNight
    }
}

impl Theme {
    /// Cycle to the next theme.
    pub fn next(&mut self) {
        let idx = THEMES.iter().position(|t| t == self).unwrap_or(0);
        *self = THEMES[(idx + 1) % THEMES.len()];
    }

    /// Cycle to the previous theme.
    pub fn prev(&mut self) {
        let idx = THEMES.iter().position(|t| t == self).unwrap_or(0);
        *self = THEMES[(idx + THEMES.len() - 1) % THEMES.len()];
    }

    /// Human-readable theme name.
    pub fn name(&self) -> &'static str {
        match self {
            Theme::TokyoNight => "Tokyo Night",
            Theme::CatppuccinMocha => "Catppuccin Mocha",
            Theme::GruvboxDark => "Gruvbox Dark",
            Theme::Nord => "Nord",
            Theme::Dracula => "Dracula",
        }
    }

    // ── Background colors ──────────────────────────────────────────────

    /// Main background color — uses terminal's native background.
    pub fn bg(&self) -> Color {
        Color::Reset
    }

    /// Surface/panel background (slightly lighter than bg).
    pub fn surface(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0x16, 0x1b, 0x22),
            Theme::CatppuccinMocha => Color::Rgb(0x18, 0x18, 0x25),
            Theme::GruvboxDark => Color::Rgb(0x28, 0x28, 0x28),
            Theme::Nord => Color::Rgb(0x3b, 0x42, 0x52),
            Theme::Dracula => Color::Rgb(0x21, 0x22, 0x2c),
        }
    }

    /// Border color for unfocused panels.
    pub fn border_color(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0x30, 0x36, 0x3d),
            Theme::CatppuccinMocha => Color::Rgb(0x31, 0x32, 0x44),
            Theme::GruvboxDark => Color::Rgb(0x3c, 0x38, 0x36),
            Theme::Nord => Color::Rgb(0x4c, 0x56, 0x6a),
            Theme::Dracula => Color::Rgb(0x44, 0x47, 0x5a),
        }
    }

    // ── Focus & highlight colors ───────────────────────────────────────

    /// Background color for the focused/cursor row.
    pub fn focused_color(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0x20, 0x0d, 0x4a),
            Theme::CatppuccinMocha => Color::Rgb(0x45, 0x47, 0x5a),
            Theme::GruvboxDark => Color::Rgb(0x50, 0x49, 0x45),
            Theme::Nord => Color::Rgb(0x43, 0x4c, 0x5e),
            Theme::Dracula => Color::Rgb(0x44, 0x47, 0x5a),
        }
    }

    /// Color for focused panel borders.
    pub fn focused_border(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0x58, 0xa6, 0xff),
            Theme::CatppuccinMocha => Color::Rgb(0x89, 0xb4, 0xfa),
            Theme::GruvboxDark => Color::Rgb(0x83, 0xa5, 0x98),
            Theme::Nord => Color::Rgb(0x88, 0xc0, 0xd0),
            Theme::Dracula => Color::Rgb(0xbd, 0x93, 0xf9),
        }
    }

    // ── Entry colors ───────────────────────────────────────────────────

    /// Color for [D] directory tags — amber family.
    pub fn dir_color(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0xe3, 0xb3, 0x41),
            Theme::CatppuccinMocha => Color::Rgb(0xf9, 0xe2, 0xaf),
            Theme::GruvboxDark => Color::Rgb(0xfa, 0xbd, 0x2f),
            Theme::Nord => Color::Rgb(0xeb, 0xcb, 0x8b),
            Theme::Dracula => Color::Rgb(0xf1, 0xfa, 0x8c),
        }
    }

    /// Color for [*] command/item tags — blue family.
    pub fn cmd_color(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0x58, 0xa6, 0xff),
            Theme::CatppuccinMocha => Color::Rgb(0x89, 0xb4, 0xfa),
            Theme::GruvboxDark => Color::Rgb(0x83, 0xa5, 0x98),
            Theme::Nord => Color::Rgb(0x88, 0xc0, 0xd0),
            Theme::Dracula => Color::Rgb(0x8b, 0xe9, 0xfd),
        }
    }

    /// Color for flag text (I C S) — orange family.
    pub fn flag_color(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0xf0, 0x88, 0x3e),
            Theme::CatppuccinMocha => Color::Rgb(0xfa, 0xb3, 0x87),
            Theme::GruvboxDark => Color::Rgb(0xfe, 0x80, 0x19),
            Theme::Nord => Color::Rgb(0xd0, 0x87, 0x70),
            Theme::Dracula => Color::Rgb(0xff, 0xb8, 0x6c),
        }
    }

    /// Color for selected item asterisk (*) — green family.
    pub fn selected_color(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0x3f, 0xb9, 0x50),
            Theme::CatppuccinMocha => Color::Rgb(0xa6, 0xe3, 0xa1),
            Theme::GruvboxDark => Color::Rgb(0xb8, 0xbb, 0x26),
            Theme::Nord => Color::Rgb(0xa3, 0xbe, 0x8c),
            Theme::Dracula => Color::Rgb(0x50, 0xfa, 0x7b),
        }
    }

    // ── Text colors ────────────────────────────────────────────────────

    /// Primary text color — white/light.
    pub fn text_color(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0xc9, 0xd1, 0xd9),
            Theme::CatppuccinMocha => Color::Rgb(0xcd, 0xd6, 0xf4),
            Theme::GruvboxDark => Color::Rgb(0xeb, 0xdb, 0xb2),
            Theme::Nord => Color::Rgb(0xec, 0xef, 0xf4),
            Theme::Dracula => Color::Rgb(0xf8, 0xf8, 0xf2),
        }
    }

    /// Tab list text color — matches dir_color for active tab indicator.
    pub fn tab_color(&self) -> Color {
        self.dir_color()
    }

    /// Unfocused/dim text and borders.
    pub fn unfocused_color(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0x48, 0x4f, 0x58),
            Theme::CatppuccinMocha => Color::Rgb(0x58, 0x5b, 0x70),
            Theme::GruvboxDark => Color::Rgb(0x66, 0x5c, 0x54),
            Theme::Nord => Color::Rgb(0x61, 0x6e, 0x88),
            Theme::Dracula => Color::Rgb(0x62, 0x72, 0xa4),
        }
    }

    /// Color for the ⚙ cfg badge background (dark blue).
    #[allow(dead_code)]
    pub fn cfg_badge_bg(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0x0d, 0x1b, 0x2a),
            Theme::CatppuccinMocha => Color::Rgb(0x1e, 0x1e, 0x2e),
            Theme::GruvboxDark => Color::Rgb(0x1d, 0x20, 0x21),
            Theme::Nord => Color::Rgb(0x2e, 0x34, 0x40),
            Theme::Dracula => Color::Rgb(0x28, 0x2a, 0x36),
        }
    }

    /// Color for the ⚡ debloat badge background (dark amber).
    #[allow(dead_code)]
    pub fn debloat_badge_bg(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0x2a, 0x1f, 0x0d),
            Theme::CatppuccinMocha => Color::Rgb(0x2a, 0x25, 0x1e),
            Theme::GruvboxDark => Color::Rgb(0x2a, 0x22, 0x0d),
            Theme::Nord => Color::Rgb(0x33, 0x2e, 0x24),
            Theme::Dracula => Color::Rgb(0x33, 0x2b, 0x1a),
        }
    }

    // ── Status colors ──────────────────────────────────────────────────

    /// Success/completion color — green.
    pub fn success_color(&self) -> Color {
        self.selected_color()
    }

    /// Failure/error color — red.
    pub fn fail_color(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0xf8, 0x51, 0x49),
            Theme::CatppuccinMocha => Color::Rgb(0xf3, 0x8b, 0xa8),
            Theme::GruvboxDark => Color::Rgb(0xfb, 0x49, 0x34),
            Theme::Nord => Color::Rgb(0xbf, 0x61, 0x6a),
            Theme::Dracula => Color::Rgb(0xff, 0x55, 0x55),
        }
    }

    /// Dimmed text color for disabled/inactive items.
    #[allow(dead_code)]
    pub fn dim_color(&self) -> Color {
        match self {
            Theme::TokyoNight => Color::Rgb(0x3a, 0x3f, 0x47),
            Theme::CatppuccinMocha => Color::Rgb(0x45, 0x47, 0x5a),
            Theme::GruvboxDark => Color::Rgb(0x50, 0x49, 0x45),
            Theme::Nord => Color::Rgb(0x4c, 0x56, 0x6a),
            Theme::Dracula => Color::Rgb(0x44, 0x47, 0x5a),
        }
    }

    // ── Icon strings ───────────────────────────────────────────────────

    /// Icon prefix for directory entries.
    pub fn dir_icon(&self) -> &'static str {
        "[D]"
    }

    /// Icon prefix for command/item entries.
    pub fn cmd_icon(&self) -> &'static str {
        "[*]"
    }

    /// Highlight symbol for the active tab.
    pub fn tab_icon(&self) -> &'static str {
        "> "
    }

    /// Symbol appended to selected items in multi-select mode.
    pub fn multi_select_icon(&self) -> &'static str {
        " *"
    }
}
