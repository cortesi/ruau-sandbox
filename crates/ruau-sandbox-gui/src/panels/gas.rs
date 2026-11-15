//! The Gas tab: the budget of a run, and the gas that the last run spent on
//! each source line.

use egui::{CursorIcon, Rect, RichText, Sense, Ui};
use eguidev::DevUiExt;
use ruau_sandbox::{GasLine, RunLimits, display_name};

use crate::{state::AppState, theme, widgets};

/// The gas budgets that the user can select.
const GAS_BUDGETS: [u64; 5] = [100_000, 1_000_000, 10_000_000, 50_000_000, 500_000_000];

/// The memory budgets that the user can select, in bytes.
const MEMORY_BUDGETS: [usize; 3] = [1 << 20, 8 << 20, 32 << 20];

/// Number of lines that the tab lists.
const MAX_ROWS: usize = 200;

/// Shows the Gas tab.
pub fn show(ui: &mut Ui, state: &mut AppState) {
    show_budget(ui, state);
    ui.add_space(10.0);
    let Some(record) = state.last_run.clone() else {
        ui.label(RichText::new("Run the program to see where it spends gas.").color(theme::MUTED));
        return;
    };
    let Some(stats) = record.outcome.stats else {
        ui.label(RichText::new("The last run did not start.").color(theme::MUTED));
        return;
    };

    let fraction = stats.gas_spent as f32 / stats.limits.gas.max(1) as f32;
    ui.dev_label(
        "gas.total",
        RichText::new(format!(
            "{} of {} gas",
            widgets::grouped(stats.gas_spent),
            widgets::grouped(stats.limits.gas)
        ))
        .strong(),
    );
    widgets::meter(ui, "gas.budget", fraction, theme::heat(fraction));
    ui.add_space(10.0);
    ui.label(
        RichText::new("Gas by source line. Select a line to show it in the editor.")
            .color(theme::MUTED)
            .small(),
    );
    ui.add_space(4.0);

    let peak = record
        .outcome
        .gas_profile
        .iter()
        .map(|line| line.gas)
        .max()
        .unwrap_or(0);
    let mut jump = None;
    egui::ScrollArea::vertical()
        .id_salt("gas.scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (index, line) in record.outcome.gas_profile.iter().take(MAX_ROWS).enumerate() {
                if show_row(ui, index, line, peak, stats.gas_spent) {
                    jump = line
                        .file
                        .clone()
                        .zip(line.line)
                        .filter(|_| !state.modified_since_run());
                }
            }
        });
    if let Some((file, line)) = jump {
        state.jump_to(&file, line);
    }
}

/// Shows the selectors of the gas and the memory budget. A change runs the
/// project again.
fn show_budget(ui: &mut Ui, state: &mut AppState) {
    let mut limits = state.limits;
    let gas_labels = GAS_BUDGETS.map(|gas| format!("{} gas", widgets::grouped(gas)));
    let memory_labels = MEMORY_BUDGETS.map(widgets::bytes);
    let mut gas_index = GAS_BUDGETS
        .iter()
        .position(|gas| *gas == limits.gas)
        .unwrap_or(0);
    let mut memory_index = MEMORY_BUDGETS
        .iter()
        .position(|memory| *memory == limits.memory_bytes)
        .unwrap_or(0);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Budget").color(theme::MUTED));
        // Each box has its own id scope: the boxes have no label, and a
        // combo box takes its egui id from its label.
        ui.push_id("gas.limit", |ui| {
            ui.dev_combo_box("gas.limit", "", &mut gas_index, &gas_labels);
        });
        ui.push_id("gas.memory", |ui| {
            ui.dev_combo_box("gas.memory", "", &mut memory_index, &memory_labels);
        });
    });
    limits.gas = GAS_BUDGETS[gas_index];
    limits.memory_bytes = MEMORY_BUDGETS[memory_index];
    if limits != state.limits {
        set_limits(state, limits);
    }
}

/// Sets the budget, runs the project within it, and stays on this tab.
fn set_limits(state: &mut AppState, limits: RunLimits) {
    let tab = state.tab;
    state.limits = limits;
    state.run();
    state.tab = tab;
}

/// Shows the gas of one source line, with a bar for its share of the most
/// expensive line. Returns whether the user clicked the row.
fn show_row(ui: &mut Ui, index: usize, line: &GasLine, peak: u64, total: u64) -> bool {
    let site = match (&line.file, line.line) {
        (Some(file), Some(number)) => format!("{}:{number}", display_name(file)),
        (Some(file), None) => display_name(file),
        (None, _) => "host".to_owned(),
    };
    let function = line.function.as_deref().unwrap_or("");
    let share = if total == 0 {
        0.0
    } else {
        line.gas as f64 * 100.0 / total as f64
    };

    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 22.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let fraction = if peak == 0 {
            0.0
        } else {
            line.gas as f32 / peak as f32
        };
        let bar = Rect::from_min_size(rect.min, egui::vec2(rect.width() * fraction, rect.height()));
        painter.rect_filled(
            bar.shrink2(egui::vec2(0.0, 2.0)),
            3,
            theme::heat(fraction).gamma_multiply(0.28),
        );
        if response.hovered() {
            painter.rect_filled(rect, 3, theme::HOVER.gamma_multiply(0.5));
        }
        let font = theme::code_font();
        let middle = rect.center().y;
        painter.text(
            egui::pos2(rect.left() + 8.0, middle),
            egui::Align2::LEFT_CENTER,
            &site,
            font.clone(),
            theme::TEXT,
        );
        painter.text(
            egui::pos2(rect.left() + rect.width() * 0.42, middle),
            egui::Align2::LEFT_CENTER,
            function,
            font.clone(),
            theme::FUNCTION,
        );
        painter.text(
            egui::pos2(rect.right() - 8.0, middle),
            egui::Align2::RIGHT_CENTER,
            format!("{}  {share:>5.1}%", widgets::grouped(line.gas)),
            font,
            theme::MUTED,
        );
    }
    eguidev::track_response(
        format!("gas.row.{index}"),
        &response,
        eguidev::WidgetMeta {
            role: eguidev::WidgetRoleMeta::Button { selected: None },
            label: Some(site),
            value: Some(eguidev::WidgetValue::Int(line.gas as i64)),
            visible: ui.is_visible() && ui.is_rect_visible(rect),
            ..eguidev::WidgetMeta::default()
        },
    );
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
