//! The Output tab: what the last run drew, printed, and returned, with the
//! resources that it used.

use egui::{Frame, Margin, RichText, Ui};
use eguidev::{DevUiExt, WidgetMeta, WidgetRole, WidgetRoleMeta, WidgetValue};
use ruau_sandbox::{Frame as TraceFrame, RunStats, display_name};

use super::canvas;
use crate::{
    state::{AppState, RunRecord},
    theme, widgets,
};

/// Part of the height of the tab that the canvas can take.
const CANVAS_SHARE: f32 = 0.6;

/// Shows the Output tab.
pub fn show(ui: &mut Ui, state: &mut AppState) {
    let Some(record) = state.last_run.clone() else {
        ui.dev_label(
            "output.empty",
            RichText::new("Run the program to see its output.").color(theme::MUTED),
        );
        return;
    };
    show_summary(ui, state, &record);
    ui.add_space(8.0);
    if !record.outcome.canvas.is_empty() {
        let max_height = (ui.available_height() * CANVAS_SHARE).max(80.0);
        canvas::show(ui, &record.outcome.canvas, max_height);
        ui.add_space(8.0);
    }
    show_console(ui, state, &record);
}

/// Shows the state of the run, and the resources that it used.
fn show_summary(ui: &mut Ui, state: &mut AppState, record: &RunRecord) {
    let playback = state
        .playback
        .as_ref()
        .map(|playback| (playback.playing, playback.out_of_gas));
    let mut action = None;
    eguidev::container(ui, "output.summary", |ui| {
        ui.horizontal(|ui| {
            let (status, color) = if record.outcome.stats.is_none() {
                ("not run", theme::WARN)
            } else if record.outcome.failure.is_some() {
                ("failed", theme::BAD)
            } else {
                match playback {
                    Some((_, true)) => ("out of gas", theme::WARN),
                    Some((true, _)) => ("animating", theme::GOOD),
                    Some((false, _)) => ("paused", theme::MUTED),
                    None => ("ok", theme::GOOD),
                }
            };
            ui.dev_label(
                "output.status",
                RichText::new(format!("Run {} · {status}", record.number))
                    .strong()
                    .color(color),
            );
            if let Some((playing, out_of_gas)) = playback {
                action = show_playback_controls(ui, state, playing, out_of_gas);
            }
            if state.modified_since_run() {
                ui.dev_label(
                    "output.stale",
                    RichText::new("edited since this run").color(theme::FAINT),
                );
            }
        });
        // The resources are on their own line: in a narrow pane they wrap,
        // and must not run into the status.
        match (record.outcome.stats, playback) {
            (Some(stats), Some(_)) => show_gas_meter(ui, stats),
            (Some(stats), None) => {
                ui.dev_label(
                    "output.stats",
                    RichText::new(stats_text(stats, record))
                        .color(theme::MUTED)
                        .small(),
                )
                .on_hover_text(
                    "Gas is the work that the VM metered. The host sets the gas and the \
                     memory budget of each run.",
                );
            }
            (None, _) => {}
        }
    });
    match action {
        Some(PlaybackAction::Toggle) => state.toggle_playing(),
        Some(PlaybackAction::Step) => state.step_frame(STEP_SECONDS),
        Some(PlaybackAction::AddGas) => state.add_gas(),
        None => {}
    }
}

/// Seconds of animation that the step button advances.
const STEP_SECONDS: f64 = 1.0 / 60.0;

/// What a control of an animation asks for.
#[derive(Debug, Clone, Copy)]
enum PlaybackAction {
    /// Play or pause.
    Toggle,
    /// Run one frame.
    Step,
    /// Give the run more gas.
    AddGas,
}

/// Shows the controls of an animation: play or pause and step, or the
/// button that adds gas when the run spent its budget.
fn show_playback_controls(
    ui: &mut Ui,
    state: &AppState,
    playing: bool,
    out_of_gas: bool,
) -> Option<PlaybackAction> {
    let mut action = None;
    if out_of_gas {
        let label = format!("Add {} gas", widgets::grouped(state.limits.gas));
        if ui
            .dev_button("animation.add_gas", label)
            .on_hover_text("The run spent its gas budget. Give it more, and the animation goes on.")
            .clicked()
        {
            action = Some(PlaybackAction::AddGas);
        }
        return action;
    }
    let label = if playing { "Pause" } else { "Resume" };
    if ui
        .dev_button("animation.toggle", label)
        .on_hover_text(
            "The host calls the script once for each frame. A paused animation spends no gas.",
        )
        .clicked()
    {
        action = Some(PlaybackAction::Toggle);
    }
    if !playing
        && ui
            .dev_button("animation.step", "Step")
            .on_hover_text("Run one frame")
            .clicked()
    {
        action = Some(PlaybackAction::Step);
    }
    action
}

/// Shows the gas of an animated run as a meter that fills toward the
/// budget. No text changes from frame to frame: the numbers are in the
/// hover of the meter and in the Gas tab.
fn show_gas_meter(ui: &mut Ui, stats: RunStats) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("gas").color(theme::MUTED).small());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.dev_label(
                "output.gas_budget",
                RichText::new(widgets::grouped(stats.limits.gas))
                    .color(theme::MUTED)
                    .small(),
            )
            .on_hover_text("The gas budget of this run");
            let fraction = stats.gas_spent as f32 / stats.limits.gas.max(1) as f32;
            widgets::meter(ui, "output.gas_meter", fraction, theme::heat(fraction)).on_hover_text(
                format!(
                    "{} of {} gas spent, peak memory {}. Each frame of the animation spends \
                     gas from the budget of the run.",
                    widgets::grouped(stats.gas_spent),
                    widgets::grouped(stats.limits.gas),
                    widgets::bytes(stats.peak_memory_bytes),
                ),
            );
        });
    });
}

/// The gas, the memory, and the time of a run.
fn stats_text(stats: RunStats, record: &RunRecord) -> String {
    format!(
        "{} of {} gas · peak {} · {}",
        widgets::grouped(stats.gas_spent),
        widgets::grouped(stats.limits.gas),
        widgets::bytes(stats.peak_memory_bytes),
        widgets::duration(record.elapsed),
    )
}

/// Shows the printed lines, the returned values, and the error of the run.
fn show_console(ui: &mut Ui, state: &mut AppState, record: &RunRecord) {
    let height = ui.available_height().max(0.0);
    let mut jump = None;
    ui.allocate_ui(egui::vec2(ui.available_width(), height), |ui| {
        eguidev::container(ui, "output.panel", |ui| {
            Frame::new()
                .fill(theme::EDITOR_BG)
                .corner_radius(4)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    let scroll_height = ui.available_height().max(0.0);
                    state.output_scroll.show(
                        egui::ScrollArea::vertical()
                            .id_salt("output.console.scroll")
                            .auto_shrink([false, false])
                            .max_height(scroll_height)
                            .min_scrolled_height(scroll_height),
                        ui,
                        "output.console",
                        |ui| {
                            ui.set_min_width(ui.available_width());
                            jump = show_console_text(ui, record);
                        },
                    );
                });
        });
    });
    if let Some((file, line)) = jump {
        state.jump_to(&file, line);
    }
}

/// Shows the text of the console. Returns the module and the line of a
/// traceback frame that the user clicked.
fn show_console_text(ui: &mut Ui, record: &RunRecord) -> Option<(String, usize)> {
    let outcome = &record.outcome;
    let mut jump = None;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        let text = ui.scope(|ui| show_run_text(ui, record)).response.rect;
        // The record holds the text of the console. Its rectangle leaves
        // out the links of the traceback, so that it does not cover them.
        eguidev::publish_rect_meta(
            ui,
            "output.text",
            text,
            WidgetMeta {
                role: WidgetRoleMeta::Plain(WidgetRole::Label),
                label: Some("output".to_owned()),
                value: Some(WidgetValue::Text(record.text())),
                visible: ui.is_visible() && ui.is_rect_visible(text),
                ..WidgetMeta::default()
            },
        );
        if let Some(failure) = &outcome.failure {
            for (index, frame) in failure.traceback.iter().enumerate() {
                if show_frame(ui, index, frame) {
                    jump = frame.line.map(|line| (frame.file.clone(), line));
                }
            }
        }
    });
    jump
}

/// Shows the printed lines, the returned values, and the error message of
/// the run.
fn show_run_text(ui: &mut Ui, record: &RunRecord) {
    let outcome = &record.outcome;
    if outcome.stats.is_none() {
        ui.label(
            RichText::new("The run did not start: fix the problems first.").color(theme::WARN),
        );
    }
    if !outcome.output.is_empty() {
        ui.add(
            egui::Label::new(
                RichText::new(outcome.output.join("\n"))
                    .monospace()
                    .color(theme::TEXT),
            )
            .wrap(),
        );
    }
    for value in &outcome.returned {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(RichText::new("return").monospace().color(theme::KEYWORD));
            ui.label(RichText::new(value).monospace().color(theme::NUMBER));
        });
    }
    if let Some(failure) = &outcome.failure {
        if !outcome.output.is_empty() || !outcome.returned.is_empty() {
            ui.add_space(6.0);
        }
        ui.add(
            egui::Label::new(
                RichText::new(format!("error: {}", failure.message))
                    .monospace()
                    .color(theme::BAD),
            )
            .wrap(),
        );
    }
    if outcome.stats.is_some()
        && outcome.output.is_empty()
        && outcome.returned.is_empty()
        && outcome.failure.is_none()
    {
        ui.label(
            RichText::new("The program printed nothing and returned nothing.").color(theme::MUTED),
        );
    }
}

/// Shows one frame of a traceback. Returns whether the user clicked it.
fn show_frame(ui: &mut Ui, index: usize, frame: &TraceFrame) -> bool {
    let function = frame
        .function
        .as_deref()
        .map_or_else(String::new, |name| format!(" in {name}"));
    let Some(line) = frame.line else {
        ui.label(
            RichText::new(format!("    at {}{function}", frame.file))
                .monospace()
                .color(theme::FAINT),
        );
        return false;
    };
    let text = format!("    at {}:{line}{function}", display_name(&frame.file));
    ui.dev_link(
        format!("output.frame.{index}"),
        RichText::new(text).monospace().color(theme::MUTED),
    )
    .on_hover_text("Show this line in the editor")
    .clicked()
}
