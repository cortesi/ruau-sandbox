//! The Output tab: one card that holds the controls of a run, what the run
//! drew, and what it printed and returned.

use std::time::Duration;

use egui::{CornerRadius, Frame, Key, KeyboardShortcut, Margin, Modifiers, RichText, Stroke, Ui};
use eguidev::{DevUiExt, WidgetMeta, WidgetRole, WidgetRoleMeta, WidgetValue};
use ruau_sandbox::{Frame as TraceFrame, RunStats, display_name};

use super::canvas;
use crate::{
    state::{AppState, FRAME_SECONDS, Play, RunRecord},
    theme,
    widgets::{self, Icon},
};

/// Keyboard shortcut that runs the project.
pub const RUN_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter);

/// Part of the height of the card that the canvas can take.
const CANVAS_SHARE: f32 = 0.6;

/// Corner radius of the card.
const CARD_RADIUS: u8 = 6;

/// What a control of the card asks for.
#[derive(Debug, Clone, Copy)]
enum Action {
    /// Run, pause, or resume, as the play button shows.
    Play,
    /// Run the project again from its start.
    Restart,
    /// Run one frame of the animation.
    Step,
    /// Give the run more gas.
    AddGas,
}

/// Shows the Output tab.
pub fn show(ui: &mut Ui, state: &mut AppState) {
    let record = state.last_run.clone();
    let height = ui.available_height();
    Frame::new()
        .fill(theme::EDITOR_BG)
        .stroke(Stroke::new(1.0, theme::DIVIDER))
        .corner_radius(CARD_RADIUS)
        .show(ui, |ui| {
            // The card fills the tab; its stroke takes one point on each side.
            ui.set_min_size(egui::vec2(ui.available_width(), (height - 2.0).max(0.0)));
            ui.spacing_mut().item_spacing.y = 0.0;
            let action = show_controls(ui, state, record.as_ref());
            widgets::tab_rule(ui);
            match &record {
                Some(record) => show_body(ui, state, record),
                None => {
                    Frame::new().inner_margin(Margin::same(12)).show(ui, |ui| {
                        ui.dev_label(
                            "output.empty",
                            RichText::new("Press play to run the program.").color(theme::MUTED),
                        );
                    });
                }
            }
            match action {
                Some(Action::Play) => state.play(),
                Some(Action::Restart) => state.run(),
                Some(Action::Step) => state.step_frame(FRAME_SECONDS),
                Some(Action::AddGas) => state.add_gas(),
                None => {}
            }
        });
}

/// Shows the header of the card: the play button, the step button and the
/// restart button of an animation, the state of the run, and its gas.
/// Returns what the user asked for.
fn show_controls(ui: &mut Ui, state: &AppState, record: Option<&RunRecord>) -> Option<Action> {
    let play = state.play_action();
    let animated = state.playback.is_some();
    let mut action = None;
    let radius = CARD_RADIUS - 1;
    Frame::new()
        .fill(theme::PANEL)
        .corner_radius(CornerRadius {
            nw: radius,
            ne: radius,
            sw: 0,
            se: 0,
        })
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            eguidev::container(ui, "output.summary", |ui| {
                ui.horizontal(|ui| {
                    if show_play_button(ui, play) {
                        action = Some(Action::Play);
                    }
                    if animated
                        && widgets::icon_button(
                            ui,
                            "animation.step",
                            "Step",
                            Icon::Step,
                            play == Play::Resume,
                        )
                        .on_hover_text("Next frame")
                        .clicked()
                    {
                        action = Some(Action::Step);
                    }
                    if let Some(record) = record {
                        show_status(ui, record, play, animated);
                    }
                    if play == Play::Spent && show_add_gas(ui, state) {
                        action = Some(Action::AddGas);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if animated && show_restart_button(ui) {
                            action = Some(Action::Restart);
                        }
                        if state.modified_since_run() && record.is_some() {
                            ui.dev_label(
                                "output.stale",
                                RichText::new("edited since this run")
                                    .color(theme::FAINT)
                                    .small(),
                            );
                        }
                    });
                });
                if let Some(record) = record
                    && let Some(stats) = record.outcome.stats
                {
                    let elapsed = state.show_times.then_some(record.elapsed);
                    show_gas(ui, stats, elapsed, animated);
                }
            });
        });
    action
}

/// Shows the play button, with what it does now. Returns whether the user
/// clicked it.
fn show_play_button(ui: &mut Ui, play: Play) -> bool {
    let shortcut = ui.ctx().format_shortcut(&RUN_SHORTCUT);
    let (icon, label, hint) = match play {
        Play::Run => (Icon::Play, "Run", format!("Run ({shortcut})")),
        Play::Pause => (Icon::Pause, "Pause", "Pause".to_owned()),
        Play::Resume => (Icon::Play, "Resume", "Resume".to_owned()),
        Play::Spent => (Icon::Play, "Resume", "Out of gas".to_owned()),
    };
    let enabled = play != Play::Spent;
    let response = widgets::play_button(ui, "action.play", label, icon, enabled);
    let response = if enabled {
        response.on_hover_text(hint)
    } else {
        response.on_disabled_hover_text(hint)
    };
    response.clicked()
}

/// Shows the button that runs the program again. Returns whether the user
/// clicked it.
fn show_restart_button(ui: &mut Ui) -> bool {
    let hint = format!(
        "Run from the start ({})",
        ui.ctx().format_shortcut(&RUN_SHORTCUT)
    );
    widgets::icon_text_button(ui, "action.restart", "Restart", Icon::Restart)
        .on_hover_text(hint)
        .clicked()
}

/// Shows the state of a run that the play button does not show: a run that
/// ended, failed, did not start, or spent its gas.
fn show_status(ui: &mut Ui, record: &RunRecord, play: Play, animated: bool) {
    let (status, color) = if record.outcome.stats.is_none() {
        ("Not run", theme::WARN)
    } else if record.outcome.failure.is_some() {
        ("Failed", theme::BAD)
    } else if play == Play::Spent {
        ("Out of gas", theme::WARN)
    } else if !animated {
        ("Finished", theme::GOOD)
    } else {
        return;
    };
    ui.dev_label("output.status", RichText::new(status).strong().color(color));
}

/// Shows the button that gives a run that spent its gas another budget.
/// Returns whether the user clicked it.
fn show_add_gas(ui: &mut Ui, state: &AppState) -> bool {
    ui.dev_button("animation.add_gas", "Add gas")
        .on_hover_text(format!("Add {} gas", widgets::grouped(state.limits.gas)))
        .clicked()
}

/// Shows the gas of the run as a meter that fills toward its budget. An
/// animated run shows only its budget, so that no text changes from frame
/// to frame: the numbers are in the hover of the meter and in the Gas tab.
fn show_gas(ui: &mut Ui, stats: RunStats, elapsed: Option<Duration>, animated: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("gas").color(theme::MUTED).small());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if animated {
                ui.dev_label(
                    "output.gas_budget",
                    RichText::new(widgets::grouped(stats.limits.gas))
                        .color(theme::MUTED)
                        .small(),
                )
                .on_hover_text("Gas budget");
            } else {
                ui.dev_label(
                    "output.stats",
                    RichText::new(stats_text(stats, elapsed))
                        .color(theme::MUTED)
                        .small(),
                )
                .on_hover_text("Gas spent of the budget, peak memory, and run time");
            }
            let fraction = stats.gas_spent as f32 / stats.limits.gas.max(1) as f32;
            widgets::meter(ui, "output.gas_meter", fraction, theme::heat(fraction)).on_hover_text(
                format!(
                    "{} of {} gas · peak {}",
                    widgets::grouped(stats.gas_spent),
                    widgets::grouped(stats.limits.gas),
                    widgets::bytes(stats.peak_memory_bytes),
                ),
            );
        });
    });
}

/// Shows the body of the card: the canvas, when the run drew, above the
/// console.
fn show_body(ui: &mut Ui, state: &mut AppState, record: &RunRecord) {
    if !record.outcome.canvas.is_empty() {
        Frame::new().inner_margin(Margin::same(12)).show(ui, |ui| {
            let max_height = (ui.available_height() * CANVAS_SHARE).max(80.0);
            ui.vertical_centered(|ui| {
                canvas::show(ui, &record.outcome.canvas, max_height);
            });
        });
        widgets::tab_rule(ui);
    }
    show_console(ui, state, record);
}

/// The gas, the memory, and, when given, the time of a run.
fn stats_text(stats: RunStats, elapsed: Option<Duration>) -> String {
    let mut text = format!(
        "{} of {} gas · peak {}",
        widgets::grouped(stats.gas_spent),
        widgets::grouped(stats.limits.gas),
        widgets::bytes(stats.peak_memory_bytes),
    );
    if let Some(elapsed) = elapsed {
        text.push_str(" · ");
        text.push_str(&widgets::duration(elapsed));
    }
    text
}

/// Shows the printed lines, the returned values, and the error of the run.
fn show_console(ui: &mut Ui, state: &mut AppState, record: &RunRecord) {
    let mut jump = None;
    eguidev::container(ui, "output.panel", |ui| {
        Frame::new().inner_margin(Margin::same(12)).show(ui, |ui| {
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
