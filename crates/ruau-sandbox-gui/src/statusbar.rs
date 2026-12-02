//! The status bar: the state of the check, and the position of the cursor.

use egui::{RichText, Sense, Ui};
use eguidev::DevUiExt;
use ruau_sandbox::Severity;

use crate::{panels::RUN_SHORTCUT, state::AppState, theme, widgets};

/// Height of the status bar.
pub const HEIGHT: f32 = 22.0;

/// Shows the status bar.
pub fn show(ui: &mut Ui, state: &AppState) {
    eguidev::container(ui, "app.status", |ui| {
        ui.horizontal(|ui| {
            ui.set_height(HEIGHT);
            let errors = count(state, Severity::Error);
            let warnings = count(state, Severity::Warning);
            let (color, text) = match (errors, warnings) {
                (0, 0) => (theme::GOOD, "No problems".to_owned()),
                (0, _) => (theme::WARN, plural(warnings, "warning")),
                (_, 0) => (theme::BAD, plural(errors, "error")),
                _ => (
                    theme::BAD,
                    format!(
                        "{}, {}",
                        plural(errors, "error"),
                        plural(warnings, "warning")
                    ),
                ),
            };
            let (dot, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 4.0, color);
            ui.dev_label("status.check", RichText::new(text).color(color).small());
            if state.show_times {
                ui.dev_label(
                    "status.check_time",
                    RichText::new(format!(
                        "checked in {}",
                        widgets::duration(state.check_time)
                    ))
                    .color(theme::FAINT)
                    .small(),
                )
                .on_hover_text("The checker runs on each edit");
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} runs", ui.ctx().format_shortcut(&RUN_SHORTCUT)))
                        .color(theme::FAINT)
                        .small(),
                );
                if let Some((line, column)) = state.cursor {
                    ui.dev_label(
                        "status.cursor",
                        RichText::new(format!("Ln {line}, Col {column}"))
                            .color(theme::MUTED)
                            .small(),
                    );
                }
            });
        });
    });
}

/// The number of diagnostics of `severity`.
fn count(state: &AppState, severity: Severity) -> usize {
    state
        .analysis
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity == severity)
        .count()
}

/// `count` with `noun`, in the plural for a count that is not one.
fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}
