//! Abyss — Whale's near-black oceanic theme.
//!
//! The canonical palette is defined in RGB (`Color::Rgb`). At startup the
//! theme is run through [`Theme::quantized`] which downgrades every color
//! to the terminal's detected capability level (256-color, 16-color, etc.).

use ratatui::style::{Color, Modifier};

use super::tokyonight::Theme;

/// Helper for concise const `Color::Rgb` definitions.
const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

// The internal constructor name is retained for upstream compatibility;
// the public canonical name is `abyss`.
#[allow(dead_code)]
mod palette {
    use super::*;

    // ── Backgrounds ─────────────────────────────────────────────────────
    pub const BG: Color = rgb(3, 7, 11); // #03070B — terminal trench
    pub const BG_DARK: Color = rgb(5, 9, 15); // #05090F — deepest panel
    pub const BG_STORM_DARK: Color = rgb(7, 17, 27); // #07111B — recessed panel
    pub const BG_STORM: Color = rgb(8, 20, 31); // #08141F — main surface
    pub const BG_HIGHLIGHT: Color = rgb(16, 38, 58); // #10263A — selected surface

    // ── Text / grays ────────────────────────────────────────────────────
    pub const FG: Color = rgb(231, 245, 255); // #E7F5FF — primary text
    pub const FG_DARK: Color = rgb(169, 195, 212); // #A9C3D4 — secondary text
    pub const FG_GUTTER: Color = rgb(63, 88, 105); // #3F5869 — dim
    pub const COMMENT: Color = rgb(105, 132, 148); // #698494 — muted
    pub const DARK3: Color = rgb(82, 108, 124); // #526C7C — medium
    pub const DARK5: Color = rgb(142, 169, 184); // #8EA9B8 — bright muted

    // ── Accent colors (TokyoNight Night) ─────────────────────────────────
    pub const BLUE: Color = rgb(76, 141, 255); // #4C8DFF
    pub const BLUE0: Color = rgb(38, 82, 145); // #265291
    pub const BLUE1: Color = rgb(67, 179, 224); // #43B3E0
    pub const CYAN: Color = rgb(39, 211, 255); // #27D3FF
    pub const GREEN: Color = rgb(87, 227, 180); // #57E3B4
    pub const GREEN1: Color = rgb(76, 207, 190); // #4CCFBE
    pub const MAGENTA: Color = rgb(106, 141, 255); // #6A8DFF
    pub const ORANGE: Color = rgb(127, 216, 255); // #7FD8FF
    pub const PURPLE: Color = rgb(167, 139, 250); // #A78BFA
    pub const RED: Color = rgb(255, 107, 122); // #FF6B7A
    pub const RED1: Color = rgb(220, 74, 91); // #DC4A5B
    pub const TEAL: Color = rgb(52, 213, 196); // #34D5C4
    pub const YELLOW: Color = rgb(243, 201, 105); // #F3C969

    pub const RED_DARK: Color = rgb(55, 18, 29); // #37121D
    pub const GREEN_DARK: Color = rgb(8, 50, 44); // #08322C
}
use palette::*;

impl Theme {
    /// Abyss theme — oceanic depth with bioluminescent state colors.
    ///
    /// Colors are defined in RGB. Call [`Theme::quantized`] to downgrade
    /// them to the terminal's supported color level before rendering.
    pub const fn groknight() -> Self {
        Self {
            bg_base: BG_STORM,
            bg_light: BG_HIGHLIGHT,
            bg_dark: rgb(10, 23, 35),
            bg_highlight: BG_HIGHLIGHT,
            bg_hover: rgb(21, 49, 74),
            bg_terminal: BG,

            accent_user: FG_DARK,
            accent_assistant: MAGENTA,
            accent_thinking: MAGENTA,
            accent_tool: DARK5,
            accent_system: BLUE,
            accent_error: RED,
            accent_success: GREEN,
            accent_running: MAGENTA,
            accent_skill: BLUE,

            text_primary: FG,
            text_secondary: FG_DARK,

            gray_dim: rgb(72, 98, 116),
            gray: COMMENT,
            gray_bright: DARK5,

            command: YELLOW,
            path: ORANGE,
            running: CYAN,
            warning: YELLOW,

            fuzzy_accent: BLUE,

            accent_plan: rgb(255, 204, 102),

            accent_verify: rgb(167, 139, 250),

            accent_remember: rgb(87, 227, 180),

            selection_border: rgb(52, 105, 139),
            prompt_border: rgb(32, 70, 96),
            prompt_border_active: CYAN,
            hover_border: rgb(22, 52, 77),

            accent_model: TEAL,

            scrollbar_bg: BG_STORM_DARK,
            scrollbar_fg: BG_HIGHLIGHT,

            diff_delete_bg: RED_DARK,
            diff_delete_fg: RED,
            diff_insert_bg: GREEN_DARK,
            diff_insert_fg: GREEN,
            diff_equal_fg: COMMENT,
            diff_gutter_fg: COMMENT,

            bg_visual: rgb(17, 48, 70),

            paste_bg: BG_STORM_DARK,
            paste_fg: FG_DARK,
            paste_dim: FG_GUTTER,

            md_heading_h1: TEAL,
            md_heading_h1_mod: Modifier::BOLD,
            md_heading_h2: BLUE,
            md_heading_h2_mod: Modifier::BOLD,
            md_heading_h3: PURPLE,
            md_heading_h3_mod: Modifier::BOLD,
            md_heading_h4: DARK5, // bright gray
            md_heading_h4_mod: Modifier::BOLD,
            md_heading_h5: COMMENT, // medium gray
            md_heading_h5_mod: Modifier::BOLD,
            md_heading_h6: DARK3, // medium gray, unbold
            md_heading_h6_mod: Modifier::empty(),
            md_code: BLUE1,
            md_task_checked: GREEN,
            md_task_unchecked: FG_DARK, // text_secondary
            md_muted: COMMENT,
            md_code_bg: rgb(10, 23, 35),
            md_text: FG_DARK,
            link_fg: CYAN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abyss_palette_has_expected_identity_colors() {
        let theme = Theme::groknight();
        assert!(matches!(theme.bg_base, Color::Rgb(8, 20, 31)));
        assert!(matches!(theme.accent_system, Color::Rgb(76, 141, 255)));
        assert!(matches!(theme.running, Color::Rgb(39, 211, 255)));
        assert!(matches!(theme.text_primary, Color::Rgb(231, 245, 255)));
    }
}
