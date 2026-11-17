//! Small widgets that the panes share.

use std::{
    f32::consts::{FRAC_PI_2, TAU},
    time::Duration,
};

use egui::{Color32, CursorIcon, FontId, Painter, Pos2, Response, Sense, Stroke, TextStyle, Ui};
use eguidev::{WidgetMeta, WidgetRoleMeta, capture_layout, track_response};

use crate::theme;

/// A short count or state shown beside the label of a tab.
#[derive(Debug, Clone)]
pub struct Badge {
    /// Text of the badge.
    pub text: String,
    /// Color of the badge.
    pub color: Color32,
}

/// Shows a tab with `label`, underlined when `selected`, and records it for
/// automation as the button `id`. The text of the badge is the value of
/// the record.
pub fn tab_button(
    ui: &mut Ui,
    id: &str,
    label: &str,
    selected: bool,
    badge: Option<Badge>,
) -> Response {
    let value = badge
        .as_ref()
        .map(|badge| eguidev::WidgetValue::Text(badge.text.clone()));
    let padding = egui::vec2(10.0, 7.0);
    let text_color = if selected { theme::TEXT } else { theme::MUTED };
    let font = TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, text_color);
    let badge = badge.map(|badge| {
        let galley =
            ui.painter()
                .layout_no_wrap(badge.text, FontId::proportional(11.0), badge.color);
        (galley, badge.color)
    });
    let badge_width = badge
        .as_ref()
        .map_or(0.0, |(galley, _)| galley.size().x + 18.0);
    let size = egui::vec2(
        galley.size().x + padding.x * 2.0 + badge_width,
        galley.size().y + padding.y * 2.0,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if response.hovered() && !selected {
            painter.rect_filled(rect.shrink2(egui::vec2(0.0, 2.0)), 5, theme::HEADER);
        }
        let text_pos = rect.min + padding;
        let text_width = galley.size().x;
        painter.galley(text_pos, galley, text_color);
        if let Some((badge_galley, color)) = badge {
            let pill = egui::Rect::from_min_size(
                egui::pos2(text_pos.x + text_width + 7.0, rect.center().y - 8.0),
                egui::vec2(badge_galley.size().x + 10.0, 16.0),
            );
            painter.rect_filled(pill, 8, color.gamma_multiply(0.18));
            let badge_pos = pill.center() - badge_galley.size() / 2.0;
            painter.galley(badge_pos, badge_galley, color);
        }
        if selected {
            painter.hline(
                rect.x_range(),
                rect.bottom() - 1.0,
                Stroke::new(2.0, theme::ACCENT),
            );
        }
    }
    track_response(
        id,
        &response,
        WidgetMeta {
            role: WidgetRoleMeta::Button {
                selected: Some(selected),
            },
            label: Some(label.to_owned()),
            value,
            layout: Some(capture_layout(ui, &response)),
            visible: ui.is_visible() && ui.is_rect_visible(rect),
            ..WidgetMeta::default()
        },
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Shows `button`, and records it for automation as the button `id` with
/// `label` and a `selected` state. `DevUiExt::dev_button` takes a text, not
/// a styled button.
pub fn styled_button(
    ui: &mut Ui,
    id: impl Into<String>,
    label: &str,
    selected: Option<bool>,
    button: egui::Button<'_>,
) -> Response {
    eguidev::track_widget_with_meta(
        ui,
        id,
        WidgetRoleMeta::Button { selected },
        Some(label.to_owned()),
        None,
        |ui| ui.add(button),
    )
}

/// A glyph that a button paints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    /// A triangle that points right.
    Play,
    /// Two bars.
    Pause,
    /// A triangle that points right, against a bar.
    Step,
    /// An arrow that turns clockwise.
    Restart,
}

/// Size of an icon button: as tall as a button with text.
const ICON_BUTTON_SIZE: egui::Vec2 = egui::vec2(30.0, 27.0);

/// Diameter of the play button.
const PLAY_BUTTON_SIZE: f32 = 36.0;

/// Height of the icon of a small button.
const ICON_SIZE: f32 = 10.0;

/// Shows a square button that paints `icon`, and records it for automation
/// as the button `id` with `label`. A button that is not `enabled` is faded
/// and takes no clicks.
pub fn icon_button(ui: &mut Ui, id: &str, label: &str, icon: Icon, enabled: bool) -> Response {
    button_shell(
        ui,
        id,
        label,
        ICON_BUTTON_SIZE,
        enabled,
        |ui, rect, active| {
            let fill = if active { theme::HOVER } else { theme::HEADER };
            ui.painter().rect_filled(rect, 6, fill);
            paint_icon(ui.painter(), rect.center(), icon, ICON_SIZE, theme::TEXT);
        },
    )
}

/// Shows the round button of the accent color that plays, pauses, and
/// runs, with `icon`, and records it for automation as the button `id`
/// with `label`.
pub fn play_button(ui: &mut Ui, id: &str, label: &str, icon: Icon, enabled: bool) -> Response {
    let size = egui::Vec2::splat(PLAY_BUTTON_SIZE);
    button_shell(ui, id, label, size, enabled, |ui, rect, active| {
        let fill = if active {
            theme::ACCENT.lerp_to_gamma(Color32::WHITE, 0.25)
        } else {
            theme::ACCENT
        };
        ui.painter()
            .circle_filled(rect.center(), PLAY_BUTTON_SIZE / 2.0, fill);
        paint_icon(ui.painter(), rect.center(), icon, 14.0, theme::ON_ACCENT);
    })
}

/// Shows a button with `icon` before `label`, and records it for automation
/// as the button `id`.
pub fn icon_text_button(ui: &mut Ui, id: &str, label: &str, icon: Icon) -> Response {
    let padding = ui.spacing().button_padding;
    let font = TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, theme::TEXT);
    let gap = 7.0;
    let size = egui::vec2(
        padding.x * 2.0 + ICON_SIZE + gap + galley.size().x,
        ICON_BUTTON_SIZE.y,
    );
    button_shell(ui, id, label, size, true, |ui, rect, active| {
        let fill = if active { theme::HOVER } else { theme::HEADER };
        let painter = ui.painter();
        painter.rect_filled(rect, 6, fill);
        let icon_center = egui::pos2(rect.left() + padding.x + ICON_SIZE / 2.0, rect.center().y);
        paint_icon(painter, icon_center, icon, ICON_SIZE, theme::TEXT);
        let text_pos = egui::pos2(
            icon_center.x + ICON_SIZE / 2.0 + gap,
            rect.center().y - galley.size().y / 2.0,
        );
        painter.galley(text_pos, galley, theme::TEXT);
    })
}

/// Size of the glyph of an icon link, in points.
const ICON_LINK_SIZE: f32 = 22.0;

/// Shows `glyph` of the icon font as a link to `url`, and records it for
/// automation as the link `id` with `label`.
pub fn icon_link(ui: &mut Ui, id: &str, label: &str, glyph: char, url: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        glyph.to_string(),
        FontId::proportional(ICON_LINK_SIZE),
        theme::MUTED,
    );
    let size = egui::vec2(galley.size().x + 8.0, ICON_BUTTON_SIZE.y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let color = if response.hovered() {
            theme::TEXT
        } else {
            theme::MUTED
        };
        // The glyphs of an icon font do not sit in the middle of their line:
        // the bounds of the shape center the icon.
        let pos = rect.center() - galley.mesh_bounds.center().to_vec2();
        ui.painter().galley(pos, galley, color);
    }
    if response.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
    }
    track_response(
        id,
        &response,
        WidgetMeta {
            role: WidgetRoleMeta::Plain(eguidev::WidgetRole::Link),
            label: Some(label.to_owned()),
            value: Some(eguidev::WidgetValue::Text(url.to_owned())),
            layout: Some(capture_layout(ui, &response)),
            visible: ui.is_visible() && ui.is_rect_visible(rect),
            ..WidgetMeta::default()
        },
    );
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Allocates a button of `size`, paints it with `paint`, and records it for
/// automation as the button `id` with `label`. `paint` receives whether the
/// pointer is over the button or presses it.
fn button_shell(
    ui: &mut Ui,
    id: &str,
    label: &str,
    size: egui::Vec2,
    enabled: bool,
    paint: impl FnOnce(&Ui, egui::Rect, bool),
) -> Response {
    ui.add_enabled_ui(enabled, |ui| {
        eguidev::track_widget_with_meta(
            ui,
            id,
            WidgetRoleMeta::Button { selected: None },
            Some(label.to_owned()),
            None,
            |ui| {
                let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                if ui.is_rect_visible(rect) {
                    let active =
                        enabled && (response.hovered() || response.is_pointer_button_down_on());
                    paint(ui, rect, active);
                }
                response
            },
        )
    })
    .inner
    .on_hover_cursor(CursorIcon::PointingHand)
}

/// Paints `icon` centered on `center`, `size` points tall.
fn paint_icon(painter: &Painter, center: Pos2, icon: Icon, size: f32, color: Color32) {
    let half = size / 2.0;
    let unit = size / 10.0;
    let triangle = |left: f32, width: f32| {
        egui::Shape::convex_polygon(
            vec![
                egui::pos2(left, center.y - half),
                egui::pos2(left + width, center.y),
                egui::pos2(left, center.y + half),
            ],
            color,
            Stroke::NONE,
        )
    };
    let bar = |left: f32, width: f32| {
        egui::Rect::from_min_max(
            egui::pos2(left, center.y - half),
            egui::pos2(left + width, center.y + half),
        )
    };
    match icon {
        // The mass of a triangle is left of its middle: a shift to the right
        // centers it to the eye.
        Icon::Play => {
            painter.add(triangle(center.x - 3.5 * unit, 9.0 * unit));
        }
        Icon::Pause => {
            painter.rect_filled(bar(center.x - 4.0 * unit, 3.0 * unit), 1, color);
            painter.rect_filled(bar(center.x + unit, 3.0 * unit), 1, color);
        }
        Icon::Step => {
            painter.add(triangle(center.x - 4.5 * unit, 7.5 * unit));
            painter.rect_filled(bar(center.x + 3.0 * unit, 2.0 * unit), 1, color);
        }
        Icon::Restart => paint_restart(painter, center, half, color),
    }
}

/// Paints an open circle of `radius` with an arrowhead at its end, which
/// turns clockwise.
fn paint_restart(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let radius = radius - 0.5;
    let start = -FRAC_PI_2 + 0.7;
    let end = -FRAC_PI_2 + TAU - 0.2;
    let at = |angle: f32| center + radius * egui::vec2(angle.cos(), angle.sin());
    let points = (0..=24)
        .map(|step| at(start + (end - start) * step as f32 / 24.0))
        .collect();
    painter.add(egui::Shape::line(points, Stroke::new(1.6, color)));
    // The arrowhead points along the circle, clockwise.
    let tip = at(end);
    let along = egui::vec2(-end.sin(), end.cos());
    let across = egui::vec2(end.cos(), end.sin());
    painter.add(egui::Shape::convex_polygon(
        vec![
            tip + along * 3.0,
            tip - along * 1.0 + across * 3.0,
            tip - along * 1.0 - across * 3.0,
        ],
        color,
        Stroke::NONE,
    ));
}

/// Shows a bar that is filled to `fraction` with `color`, and records it for
/// automation as the progress bar `id`.
pub fn meter(ui: &mut Ui, id: &str, fraction: f32, color: Color32) -> Response {
    let fraction = fraction.clamp(0.0, 1.0);
    eguidev::track_widget_with_meta(
        ui,
        id,
        WidgetRoleMeta::Plain(eguidev::WidgetRole::ProgressBar),
        None,
        Some(eguidev::WidgetValue::Float(f64::from(fraction))),
        |ui| {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 8.0), Sense::hover());
            if ui.is_rect_visible(rect) {
                let painter = ui.painter();
                painter.rect_filled(rect, 4, theme::HEADER);
                let filled = egui::Rect::from_min_size(
                    rect.min,
                    egui::vec2(rect.width() * fraction, rect.height()),
                );
                painter.rect_filled(filled, 4, color);
            }
            response
        },
    )
}

/// Shows the line that separates a row of tabs from the pane below it.
pub fn tab_rule(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, theme::DIVIDER);
}

/// Formats `value` with a separator between each group of three digits.
#[must_use]
pub fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut text = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// Formats a number of bytes as KiB or MiB.
#[must_use]
pub fn bytes(value: usize) -> String {
    const KIB: f64 = 1024.0;
    let value = value as f64;
    if value < KIB * KIB {
        format!("{:.0} KiB", value / KIB)
    } else {
        format!("{:.1} MiB", value / (KIB * KIB))
    }
}

/// Formats a duration as milliseconds, or as microseconds below one
/// millisecond.
#[must_use]
pub fn duration(value: Duration) -> String {
    let micros = value.as_micros();
    if micros < 1000 {
        format!("{micros} µs")
    } else {
        format!("{:.1} ms", micros as f64 / 1000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, bytes, duration, grouped};

    #[test]
    fn numbers_format_for_display() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(20_000_000), "20,000,000");
        assert_eq!(bytes(150_936), "147 KiB");
        assert_eq!(bytes(32 * 1024 * 1024), "32.0 MiB");
        assert_eq!(duration(Duration::from_micros(850)), "850 µs");
        assert_eq!(duration(Duration::from_micros(12_340)), "12.3 ms");
    }
}
