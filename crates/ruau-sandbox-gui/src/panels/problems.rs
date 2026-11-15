//! The Problems tab: the diagnostics of the project.

use egui::{CursorIcon, Frame, Margin, RichText, Sense, Ui};
use eguidev::DevUiExt;
use ruau_sandbox::{Diagnostic, Severity, display_name};

use crate::{state::AppState, theme};

/// Shows the Problems tab.
pub fn show(ui: &mut Ui, state: &mut AppState) {
    let mut jump = None;
    egui::ScrollArea::vertical()
        .id_salt("problems.scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if state.analysis.diagnostics.is_empty() {
                ui.dev_label(
                    "problems.empty",
                    RichText::new("No problems").color(theme::GOOD),
                );
                ui.label(
                    RichText::new(
                        "The checker runs as you type. A module with `--!strict` reports \
                         each type error.",
                    )
                    .color(theme::MUTED),
                );
                return;
            }
            for (index, diagnostic) in state.analysis.diagnostics.iter().enumerate() {
                if show_problem(ui, index, diagnostic) {
                    jump = Some((diagnostic.file.clone(), diagnostic.span.line));
                }
            }
        });
    if let Some((file, line)) = jump {
        state.jump_to(&file, line);
    }
}

/// Shows one diagnostic as a card. Returns whether the user clicked it.
fn show_problem(ui: &mut Ui, index: usize, diagnostic: &Diagnostic) -> bool {
    let (severity, color) = match diagnostic.severity {
        Severity::Error => ("error", theme::BAD),
        Severity::Warning => ("warning", theme::WARN),
    };
    let mut clicked = false;
    eguidev::container(ui, format!("problems.{index}"), |ui| {
        let card = Frame::new()
            .fill(theme::PANEL)
            .corner_radius(6)
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.dev_label(
                        format!("problems.{index}.severity"),
                        RichText::new(severity).color(color).strong().small(),
                    );
                    ui.dev_label(
                        format!("problems.{index}.location"),
                        RichText::new(format!(
                            "{}:{}:{}",
                            display_name(&diagnostic.file),
                            diagnostic.span.line,
                            diagnostic.span.column
                        ))
                        .color(theme::MUTED)
                        .small(),
                    );
                    if let Some(category) = &diagnostic.category {
                        ui.dev_label(
                            format!("problems.{index}.category"),
                            RichText::new(category).color(theme::FAINT).small(),
                        );
                    }
                });
                ui.dev_label(
                    format!("problems.{index}.message"),
                    RichText::new(&diagnostic.message).color(theme::TEXT),
                );
            });
        let response = ui
            .interact(
                card.response.rect,
                ui.scope_id().with(("problem", index)),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Show this line in the editor");
        clicked = response.clicked();
        ui.add_space(6.0);
    });
    clicked
}
