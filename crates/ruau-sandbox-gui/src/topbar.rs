//! The top bar: the title, the examples menu, the links, and the run button.

use egui::{
    FontFamily, FontId, Key, KeyboardShortcut, Modifiers, RichText, TextFormat, Ui, text::LayoutJob,
};
use eguidev::DevUiExt;
use ruau_sandbox::{EXAMPLES, Example};

use crate::{state::AppState, theme, widgets};

/// Keyboard shortcut that runs the project.
pub const RUN_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter);

/// The repository of Ruau.
const RUAU_REPO_URL: &str = "https://github.com/cortesi/ruau";

/// The API documentation of Ruau.
const RUAU_DOCS_URL: &str = "https://docs.rs/ruau";

/// The repository of the sandbox.
const SANDBOX_REPO_URL: &str = "https://github.com/cortesi/ruau-sandbox";

/// Width of the examples menu.
const MENU_WIDTH: f32 = 340.0;

/// Shows the top bar.
pub fn show(ui: &mut Ui, state: &mut AppState) {
    eguidev::container(ui, "app.toolbar", |ui| {
        ui.horizontal(|ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.dev_hyperlink_to(
                    "app.title.ruau",
                    RichText::new("Ruau").strong().size(18.0),
                    RUAU_REPO_URL,
                )
                .on_hover_text("Ruau: a pure Rust implementation of Luau");
                ui.heading(RichText::new("Sandbox").color(theme::TEXT));
            });
            ui.add_space(10.0);
            ui.dev_menu_button("examples.menu", "Examples  ⏷", |ui| {
                show_examples_menu(ui, state);
            });
            if let Some(example) = state.example {
                let title = if state.modified {
                    format!("{} (edited)", example.title)
                } else {
                    example.title.to_owned()
                };
                ui.dev_label("examples.current", RichText::new(title).color(theme::MUTED))
                    .on_hover_text(example.summary);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let hint = format!(
                    "Run the program ({})",
                    ui.ctx().format_shortcut(&RUN_SHORTCUT)
                );
                let run =
                    egui::Button::new(RichText::new("▶  Run").strong().color(theme::ON_ACCENT))
                        .fill(theme::ACCENT);
                if widgets::styled_button(ui, "action.run", "Run", None, run)
                    .on_hover_text(hint)
                    .clicked()
                {
                    state.run();
                }
                ui.add_space(6.0);
                ui.dev_hyperlink_to("link.source", "Source", SANDBOX_REPO_URL)
                    .on_hover_text("The source of this sandbox");
                ui.dev_hyperlink_to("link.docs", "Docs", RUAU_DOCS_URL)
                    .on_hover_text("The API documentation of Ruau");
                ui.dev_hyperlink_to("link.repo", "GitHub", RUAU_REPO_URL)
                    .on_hover_text("The repository of Ruau");
            });
        });
    });
}

/// Shows the examples, under the heading of each group.
fn show_examples_menu(ui: &mut Ui, state: &mut AppState) {
    ui.set_min_width(MENU_WIDTH);
    ui.set_max_width(MENU_WIDTH);
    // A menu limits its own height. The list of examples is long, so it
    // takes the height of the window below the top bar.
    let height = (ui.ctx().content_rect().bottom() - ui.cursor().top() - 24.0).max(120.0);
    ui.set_max_height(height);
    let current = state.example.map(|example| example.slug);
    let mut load = None;
    state.examples_scroll.show(
        egui::ScrollArea::vertical()
            .id_salt("examples.scroll")
            .max_height(height),
        ui,
        "examples.scroll",
        |ui| {
            let mut group = "";
            for example in EXAMPLES {
                if example.group != group {
                    if !group.is_empty() {
                        ui.add_space(6.0);
                    }
                    group = example.group;
                    ui.label(
                        RichText::new(group.to_uppercase())
                            .color(theme::FAINT)
                            .size(11.0)
                            .strong(),
                    );
                }
                let selected = current == Some(example.slug);
                let button = egui::Button::new(example_text(example, selected))
                    .frame(false)
                    .min_size(egui::vec2(MENU_WIDTH, 0.0));
                let id = format!("examples.item.{}", example.slug);
                if widgets::styled_button(ui, id, example.title, Some(selected), button).clicked() {
                    load = Some(example);
                }
            }
        },
    );
    if let Some(example) = load {
        state.load_example(example);
        ui.close();
    }
}

/// The title of an example above its summary.
fn example_text(example: &Example, selected: bool) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = MENU_WIDTH - 16.0;
    job.append(
        example.title,
        0.0,
        TextFormat {
            font_id: FontId::new(14.0, FontFamily::Proportional),
            color: if selected { theme::ACCENT } else { theme::TEXT },
            ..TextFormat::default()
        },
    );
    job.append(
        &format!("\n{}", example.summary),
        0.0,
        TextFormat {
            font_id: FontId::new(12.0, FontFamily::Proportional),
            color: theme::MUTED,
            ..TextFormat::default()
        },
    );
    job
}
