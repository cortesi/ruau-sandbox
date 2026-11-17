//! Colors, fonts, and the egui style of the sandbox.

use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, Style,
    TextStyle, Visuals,
};

/// The UI font.
const FONT_INTER: &[u8] = include_bytes!("../assets/fonts/Inter.ttf");
/// The code font.
const FONT_JETBRAINS_MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");

/// Name of the UI font in the font definitions.
const UI_FONT: &str = "inter";
/// Name of the code font in the font definitions.
const MONO_FONT: &str = "jetbrains-mono";

/// Size of code text, in points.
pub const CODE_SIZE: f32 = 13.0;

/// Window background.
pub const BACKGROUND: Color32 = Color32::from_rgb(0x10, 0x12, 0x18);
/// Background of a raised surface, such as a card.
pub const PANEL: Color32 = Color32::from_rgb(0x18, 0x1c, 0x24);
/// Background of a header or an inactive control.
pub const HEADER: Color32 = Color32::from_rgb(0x1f, 0x24, 0x2e);
/// Background of a hovered control.
pub const HOVER: Color32 = Color32::from_rgb(0x29, 0x31, 0x3d);
/// Background of a hovered control that holds a value, such as a picker.
pub const CONTROL_HOVER: Color32 = Color32::from_rgb(0x34, 0x3d, 0x4b);
/// Border of a control that holds a value.
pub const CONTROL_BORDER: Color32 = Color32::from_rgb(0x3f, 0x4a, 0x5b);
/// Background of the editor and of code listings.
pub const EDITOR_BG: Color32 = Color32::from_rgb(0x0c, 0x0e, 0x14);
/// Line numbers.
pub const GUTTER: Color32 = Color32::from_rgb(0x51, 0x5c, 0x6e);
/// Primary text.
pub const TEXT: Color32 = Color32::from_rgb(0xea, 0xed, 0xf3);
/// Secondary text.
pub const MUTED: Color32 = Color32::from_rgb(0x9a, 0xa4, 0xb6);
/// Text that recedes, such as a hint.
pub const FAINT: Color32 = Color32::from_rgb(0x6b, 0x76, 0x8a);
/// The accent color: links, the selected tab, the run button.
pub const ACCENT: Color32 = Color32::from_rgb(0x67, 0xd8, 0xef);
/// Text on an accent fill.
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x06, 0x1a, 0x20);
/// Lines between surfaces.
pub const DIVIDER: Color32 = Color32::from_rgb(0x2a, 0x32, 0x3e);
/// Success.
pub const GOOD: Color32 = Color32::from_rgb(0x6d, 0xdb, 0x8b);
/// Warning.
pub const WARN: Color32 = Color32::from_rgb(0xf2, 0xc4, 0x66);
/// Error.
pub const BAD: Color32 = Color32::from_rgb(0xff, 0x7a, 0x7a);
/// Keywords in code.
pub const KEYWORD: Color32 = Color32::from_rgb(0xc7, 0x92, 0xea);
/// Numbers in code.
pub const NUMBER: Color32 = Color32::from_rgb(0xf7, 0xc8, 0x73);
/// Strings in code.
pub const STRING: Color32 = Color32::from_rgb(0x9c, 0xd6, 0x7a);
/// Comments in code.
pub const COMMENT: Color32 = Color32::from_rgb(0x6f, 0x7b, 0x8f);
/// Builtin names in code.
pub const BUILTIN: Color32 = Color32::from_rgb(0x82, 0xaa, 0xff);
/// Type names in code.
pub const TYPE: Color32 = Color32::from_rgb(0x7f, 0xd6, 0xc2);
/// Function names in code.
pub const FUNCTION: Color32 = Color32::from_rgb(0xe6, 0xc0, 0x8a);

/// The code font at the size of code text.
#[must_use]
pub fn code_font() -> FontId {
    FontId::new(CODE_SIZE, FontFamily::Monospace)
}

/// The color of a gas mark for a line that spent `fraction` of the gas of
/// the most expensive line.
#[must_use]
pub fn heat(fraction: f32) -> Color32 {
    let fraction = fraction.clamp(0.0, 1.0);
    let mix = |cool: u8, hot: u8| {
        (f32::from(cool) + (f32::from(hot) - f32::from(cool)) * fraction).round() as u8
    };
    Color32::from_rgb(mix(0x3f, 0xff), mix(0x8f, 0x8a), mix(0xa8, 0x4c))
}

/// Registers the UI font and the code font.
pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        UI_FONT.to_string(),
        FontData::from_static(FONT_INTER).into(),
    );
    fonts.font_data.insert(
        MONO_FONT.to_string(),
        FontData::from_static(FONT_JETBRAINS_MONO).into(),
    );

    prepend_family(&mut fonts, FontFamily::Proportional, UI_FONT);
    prepend_family(&mut fonts, FontFamily::Monospace, MONO_FONT);
    ctx.set_fonts(fonts);
}

/// Puts `font` first in the fallback list of `family`.
fn prepend_family(fonts: &mut FontDefinitions, family: FontFamily, font: &str) {
    let stack = fonts.families.entry(family).or_default();
    stack.retain(|name| name != font);
    stack.insert(0, font.to_string());
}

/// Applies the sandbox style to `ctx`.
pub fn apply(ctx: &Context) {
    let mut style = Style {
        visuals: Visuals::dark(),
        ..(*ctx.global_style()).clone()
    };
    style.text_styles = [
        (
            TextStyle::Small,
            FontId::new(12.0, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (
            TextStyle::Button,
            FontId::new(14.0, FontFamily::Proportional),
        ),
        (
            TextStyle::Heading,
            FontId::new(18.0, FontFamily::Proportional),
        ),
        (TextStyle::Monospace, code_font()),
    ]
    .into();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.menu_margin = egui::Margin::same(8);

    let visuals = &mut style.visuals;
    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = PANEL;
    visuals.window_stroke = Stroke::new(1.0, DIVIDER);
    visuals.extreme_bg_color = EDITOR_BG;
    visuals.hyperlink_color = ACCENT;
    visuals.selection.bg_fill = ACCENT.gamma_multiply(0.28);
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    let radius = CornerRadius::same(6);
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = radius;
        widget.fg_stroke = Stroke::new(1.0, TEXT);
        widget.bg_stroke = Stroke::NONE;
    }
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, DIVIDER);
    visuals.widgets.inactive.bg_fill = HEADER;
    visuals.widgets.inactive.weak_bg_fill = HEADER;
    visuals.widgets.hovered.bg_fill = HOVER;
    visuals.widgets.hovered.weak_bg_fill = HOVER;
    visuals.widgets.active.bg_fill = HOVER;
    visuals.widgets.active.weak_bg_fill = HOVER;
    visuals.widgets.open.bg_fill = HOVER;
    visuals.widgets.open.weak_bg_fill = HOVER;
    ctx.set_global_style(style);
}
