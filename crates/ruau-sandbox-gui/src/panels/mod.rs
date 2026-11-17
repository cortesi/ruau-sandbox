//! The results pane: a row of tabs, and the panel of the selected tab.

use egui::{Frame, Margin, Ui};
use ruau_sandbox::Severity;

use crate::{
    state::{AppState, Tab},
    theme,
    widgets::{self, Badge},
};

mod api;
mod bytecode;
mod canvas;
mod gas;
mod output;
mod problems;

pub use output::RUN_SHORTCUT;

/// Shows the results pane.
pub fn show(ui: &mut Ui, state: &mut AppState) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        show_tabs(ui, state);
        widgets::tab_rule(ui);
        Frame::new()
            .inner_margin(Margin {
                left: 2,
                right: 0,
                top: 10,
                bottom: 0,
            })
            .show(ui, |ui| match state.tab {
                Tab::Output => output::show(ui, state),
                Tab::Problems => problems::show(ui, state),
                Tab::Bytecode => bytecode::show(ui, state),
                Tab::Gas => gas::show(ui, state),
                Tab::Api => api::show(ui, state),
            });
    });
}

/// Shows the row of tabs.
fn show_tabs(ui: &mut Ui, state: &mut AppState) {
    eguidev::container(ui, "results.tabs", |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for tab in Tab::ALL {
                let badge = match tab {
                    Tab::Problems => problem_badge(state),
                    _ => None,
                };
                if widgets::tab_button(ui, tab.id(), tab.title(), state.tab == tab, badge).clicked()
                {
                    state.tab = tab;
                }
            }
        });
    });
}

/// The count of the problems, in the color of the most severe one.
fn problem_badge(state: &AppState) -> Option<Badge> {
    let diagnostics = &state.analysis.diagnostics;
    if diagnostics.is_empty() {
        return None;
    }
    let color = if diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
        theme::BAD
    } else {
        theme::WARN
    };
    Some(Badge {
        text: diagnostics.len().to_string(),
        color,
    })
}
