//! Painting of the drawing commands of the `canvas` host module.

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui};
use eguidev::{WidgetMeta, WidgetRole, WidgetRoleMeta, WidgetValue, track_response};
use ruau_sandbox::{CANVAS_HEIGHT, CANVAS_WIDTH, Color, DrawCommand};

use crate::theme;

/// Shows `commands` on a canvas that fills the width of `ui`, up to
/// `max_height`, and keeps the proportions of the canvas.
pub fn show(ui: &mut Ui, commands: &[DrawCommand], max_height: f32) {
    let aspect = CANVAS_WIDTH / CANVAS_HEIGHT;
    let width = ui.available_width().min(max_height * aspect).max(1.0);
    let size = egui::vec2(width, width / aspect);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        paint(ui, rect, commands);
    }
    track_response(
        "output.canvas",
        &response,
        WidgetMeta {
            role: WidgetRoleMeta::Plain(WidgetRole::Image),
            label: Some("canvas".to_owned()),
            value: Some(WidgetValue::Int(commands.len() as i64)),
            visible: ui.is_visible() && ui.is_rect_visible(rect),
            ..WidgetMeta::default()
        },
    );
}

/// Paints `commands` into `rect`.
fn paint(ui: &Ui, rect: Rect, commands: &[DrawCommand]) {
    let scale = rect.width() / CANVAS_WIDTH;
    let painter = ui.painter().with_clip_rect(rect);
    let point = |[x, y]: [f32; 2]| Pos2::new(rect.min.x + x * scale, rect.min.y + y * scale);
    painter.rect_filled(rect, 4, color32(Color::BACKGROUND));
    for command in commands {
        match command {
            DrawCommand::Clear { color } => {
                painter.rect_filled(rect, 4, color32(*color));
            }
            DrawCommand::Line {
                from,
                to,
                color,
                width,
            } => {
                painter.line_segment(
                    [point(*from), point(*to)],
                    Stroke::new(width * scale, color32(*color)),
                );
            }
            DrawCommand::Rect { min, size, color } => {
                let corner = point(*min);
                let shape = Rect::from_two_pos(
                    corner,
                    corner + egui::vec2(size[0] * scale, size[1] * scale),
                );
                painter.rect_filled(shape, 0, color32(*color));
            }
            DrawCommand::Circle {
                center,
                radius,
                color,
            } => {
                painter.circle_filled(point(*center), radius.abs() * scale, color32(*color));
            }
            DrawCommand::Ring {
                center,
                radius,
                color,
                width,
            } => {
                painter.circle_stroke(
                    point(*center),
                    radius.abs() * scale,
                    Stroke::new(width * scale, color32(*color)),
                );
            }
            DrawCommand::Polyline {
                points,
                color,
                width,
            } => {
                painter.add(egui::Shape::line(
                    points.iter().copied().map(point).collect(),
                    Stroke::new(width * scale, color32(*color)),
                ));
            }
            DrawCommand::Polygon { points, color } => {
                painter.add(egui::Shape::convex_polygon(
                    points.iter().copied().map(point).collect(),
                    color32(*color),
                    Stroke::NONE,
                ));
            }
            DrawCommand::Text {
                position,
                text,
                color,
                size,
            } => {
                painter.text(
                    point(*position),
                    Align2::LEFT_TOP,
                    text,
                    FontId::proportional(size * scale),
                    color32(*color),
                );
            }
        }
    }
    painter.rect_stroke(
        rect,
        4,
        Stroke::new(1.0, theme::DIVIDER),
        egui::StrokeKind::Inside,
    );
}

/// Converts a canvas color.
fn color32(color: Color) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
}
