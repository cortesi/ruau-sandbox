//! Small widgets that the panes share.

use std::time::Duration;

use egui::{Color32, CursorIcon, FontId, Response, Sense, Stroke, TextStyle, Ui};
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
