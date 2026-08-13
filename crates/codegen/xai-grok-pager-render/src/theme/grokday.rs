//! Pearl — Whale's calm daylight counterpart to Abyss.

use ratatui::style::{Color, Modifier};

use super::tokyonight::Theme;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

#[allow(dead_code)]
mod palette {
    use super::*;

    pub const BG: Color = rgb(247, 251, 253); // #F7FBFD
    pub const BG_DARK: Color = rgb(241, 247, 250); // #F1F7FA
    pub const BG_STORM_DARK: Color = rgb(230, 241, 246); // #E6F1F6
    pub const BG_STORM: Color = rgb(241, 247, 250); // #F1F7FA
    pub const BG_HIGHLIGHT: Color = rgb(220, 236, 243); // #DCECF3

    // ── Text / grays (neutral dark) ──────────────────────────────────────
    pub const FG: Color = rgb(16, 42, 58); // #102A3A
    pub const FG_DARK: Color = rgb(53, 86, 106); // #35566A
    pub const FG_GUTTER: Color = rgb(151, 178, 191); // #97B2BF
    pub const COMMENT: Color = rgb(94, 125, 142); // #5E7D8E
    pub const DARK3: Color = rgb(118, 148, 163); // #7694A3
    pub const DARK5: Color = rgb(70, 104, 122); // #46687A

    // ── Accent colors (deepened for light-background contrast) ───────────
    pub const BLUE: Color = rgb(29, 99, 213); // #1D63D5
    pub const BLUE0: Color = rgb(31, 72, 137); // #1F4889
    pub const BLUE1: Color = rgb(0, 112, 155); // #00709B
    pub const CYAN: Color = rgb(0, 124, 168); // #007CA8
    pub const GREEN: Color = rgb(8, 122, 89); // #087A59
    pub const GREEN1: Color = rgb(0, 132, 113); // #008471
    pub const MAGENTA: Color = rgb(64, 88, 214); // #4058D6
    pub const ORANGE: Color = rgb(0, 112, 155); // #00709B
    pub const PURPLE: Color = rgb(112, 72, 181); // #7048B5
    pub const RED: Color = rgb(198, 62, 85); // #C63E55
    pub const RED1: Color = rgb(171, 43, 62); // #AB2B3E
    pub const TEAL: Color = rgb(0, 125, 113); // #007D71
    pub const YELLOW: Color = rgb(145, 101, 0); // #916500

    pub const RED_LIGHT: Color = rgb(252, 230, 234);
    pub const GREEN_LIGHT: Color = rgb(220, 244, 236);
}
use palette::*;

impl Theme {
    pub const fn grokday() -> Self {
        Self {
            bg_base: BG_STORM,
            bg_light: BG_HIGHLIGHT,
            bg_dark: rgb(230, 241, 246),
            bg_highlight: BG_HIGHLIGHT,
            bg_hover: rgb(210, 229, 237),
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

            gray_dim: rgb(132, 160, 175),
            gray: COMMENT,
            gray_bright: DARK5,

            command: YELLOW,
            path: ORANGE,
            running: CYAN,
            warning: YELLOW,

            fuzzy_accent: BLUE,

            accent_plan: rgb(145, 101, 0),

            accent_verify: rgb(112, 72, 181),

            accent_remember: rgb(8, 122, 89),

            selection_border: rgb(116, 163, 186),
            prompt_border: rgb(165, 198, 213),
            prompt_border_active: CYAN,
            hover_border: rgb(196, 219, 229),

            accent_model: TEAL,

            scrollbar_bg: BG_STORM_DARK,
            scrollbar_fg: rgb(184, 208, 220),

            diff_delete_bg: RED_LIGHT,
            diff_delete_fg: RED,
            diff_insert_bg: GREEN_LIGHT,
            diff_insert_fg: GREEN,
            diff_equal_fg: COMMENT,
            diff_gutter_fg: COMMENT,

            bg_visual: rgb(198, 222, 232),

            paste_bg: BG_HIGHLIGHT,
            paste_fg: FG_DARK,
            paste_dim: FG_GUTTER,

            md_heading_h1: TEAL,
            md_heading_h1_mod: Modifier::BOLD,
            md_heading_h2: BLUE,
            md_heading_h2_mod: Modifier::BOLD,
            md_heading_h3: PURPLE,
            md_heading_h3_mod: Modifier::BOLD,
            md_heading_h4: DARK5,
            md_heading_h4_mod: Modifier::BOLD,
            md_heading_h5: COMMENT,
            md_heading_h5_mod: Modifier::BOLD,
            md_heading_h6: DARK3,
            md_heading_h6_mod: Modifier::empty(),
            md_code: BLUE1,
            md_task_checked: GREEN,
            md_task_unchecked: FG_DARK,
            md_muted: COMMENT,
            md_code_bg: rgb(230, 241, 246),
            md_text: FG_DARK,
            link_fg: BLUE,
        }
    }
}
