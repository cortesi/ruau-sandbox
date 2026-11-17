//! The top bar: the title, the examples menu, and a link to the repository.

use egui::{
    FontFamily, FontId, Galley, RichText, Stroke, TextFormat, Ui, containers::menu::MenuButton,
    special_emojis, text::LayoutJob,
};
use eguidev::{
    DevUiExt, WidgetMeta, WidgetRole, WidgetRoleMeta, WidgetValue, capture_layout, track_response,
};
use ruau_sandbox::{EXAMPLES, Example};

use crate::{state::AppState, theme, widgets};

/// The repository of Ruau.
const RUAU_REPO_URL: &str = "https://github.com/cortesi/ruau";

/// Height of the top bar: the height of a button.
const TOOLBAR_HEIGHT: f32 = 27.0;

/// Width of the examples menu.
const MENU_WIDTH: f32 = 340.0;

/// Width of an item of the examples menu: the scroll bar takes the rest.
const ITEM_WIDTH: f32 = MENU_WIDTH - 10.0;

/// Space between the left edge of a menu item and its text.
const ITEM_INDENT: i8 = 12;

/// Shows the top bar.
pub fn show(ui: &mut Ui, state: &mut AppState) {
    eguidev::container(ui, "app.toolbar", |ui| {
        // The row takes the height of its tallest control from the start: a
        // horizontal layout centers each item on the height of the row when
        // the item is added.
        let row = egui::vec2(ui.available_width(), TOOLBAR_HEIGHT);
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(row, layout, |ui| {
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
            ui.add_space(14.0);
            show_caption(ui, "EXAMPLE");
            ui.scope(|ui| {
                // The picker is a control that holds a value: a lighter fill
                // and a border set it apart from the plain buttons.
                let widgets = &mut ui.visuals_mut().widgets;
                widgets.inactive.weak_bg_fill = theme::HOVER;
                widgets.inactive.bg_stroke = Stroke::new(1.0, theme::CONTROL_BORDER);
                for visuals in [&mut widgets.hovered, &mut widgets.active, &mut widgets.open] {
                    visuals.weak_bg_fill = theme::CONTROL_HOVER;
                    visuals.bg_stroke = Stroke::new(1.0, theme::CONTROL_BORDER);
                }
                show_example_picker(ui, state);
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                widgets::icon_link(
                    ui,
                    "link.repo",
                    "GitHub",
                    special_emojis::GITHUB,
                    RUAU_REPO_URL,
                )
                .on_hover_text("Ruau on GitHub");
            });
        });
    });
}

/// Shows a small caption that shares its baseline with the text of the
/// buttons of the row. Centered on the row, the smaller text would sit
/// higher than the text of a button.
fn show_caption(ui: &mut Ui, text: &str) {
    let painter = ui.painter();
    let caption = painter.layout_no_wrap(text.to_owned(), FontId::proportional(11.0), theme::FAINT);
    let button_font = egui::TextStyle::Button.resolve(ui.style());
    let button_text = painter.layout_no_wrap("W".to_owned(), button_font, theme::TEXT);
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(caption.size().x, TOOLBAR_HEIGHT),
        egui::Sense::hover(),
    );
    // A button centers its text on the row.
    let baseline = rect.center().y - button_text.size().y / 2.0 + baseline_offset(&button_text);
    let top = baseline - baseline_offset(&caption);
    ui.painter()
        .galley(egui::pos2(rect.left(), top), caption, theme::FAINT);
}

/// The distance from the top of `galley` to the baseline of its first row.
fn baseline_offset(galley: &Galley) -> f32 {
    galley
        .rows
        .first()
        .and_then(|row| row.glyphs.first().map(|glyph| row.pos.y + glyph.pos.y))
        .unwrap_or_else(|| galley.size().y)
}

/// Shows the title of the current example as a button that opens the
/// examples menu, and marks a project that differs from its example.
fn show_example_picker(ui: &mut Ui, state: &mut AppState) {
    let example = state.example;
    let title = example.map_or("Untitled", |example| example.title);
    // The arrow is painted, so that it is centered on the text: the arrow
    // glyphs of the fonts sit above the middle of the line. The spaces after
    // the text keep room for it.
    let button = egui::Button::new(
        RichText::new(format!("{title}\u{a0}\u{a0}\u{a0}\u{a0}"))
            .strong()
            .color(theme::TEXT),
    );
    let (response, menu) = MenuButton::from_button(button).ui(ui, |ui| {
        eguidev::container(ui, "examples.menu.menu", |ui| {
            show_examples_menu(ui, state);
        });
    });
    let rect = response.rect;
    paint_menu_arrow(ui, egui::pos2(rect.right() - 15.0, rect.center().y));
    track_response(
        "examples.menu",
        &response,
        WidgetMeta {
            role: WidgetRoleMeta::Plain(WidgetRole::MenuButton),
            label: Some(title.to_owned()),
            value: Some(WidgetValue::Bool(menu.is_some())),
            layout: Some(capture_layout(ui, &response)),
            visible: ui.is_visible() && ui.is_rect_visible(rect),
            ..WidgetMeta::default()
        },
    );
    let hint = example.map_or("Choose an example", |example| example.summary);
    response
        .on_hover_text(hint)
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if example.is_some() && state.modified {
        ui.dev_label(
            "examples.edited",
            RichText::new("edited").color(theme::FAINT).small(),
        )
        .on_hover_text("Changed since the example loaded");
    }
}

/// Paints a small arrow that points down, centered on `center`.
fn paint_menu_arrow(ui: &Ui, center: egui::Pos2) {
    let (half_width, half_height) = (4.0, 2.5);
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(center.x - half_width, center.y - half_height),
            egui::pos2(center.x + half_width, center.y - half_height),
            egui::pos2(center.x, center.y + half_height),
        ],
        theme::TEXT,
        Stroke::NONE,
    ));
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
                if show_example_item(ui, example, current == Some(example.slug)) {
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

/// Shows one example of the menu, marked when it is `selected`. Returns
/// whether the user clicked it.
fn show_example_item(ui: &mut Ui, example: &'static Example, selected: bool) -> bool {
    // The background goes behind the text, so it takes its place in the
    // painter before the text does.
    let background = ui.painter().add(egui::Shape::Noop);
    let width = ITEM_WIDTH - f32::from(ITEM_INDENT);
    let button = egui::Button::new(example_text(example, selected))
        .frame(false)
        .min_size(egui::vec2(width, 0.0));
    let id = format!("examples.item.{}", example.slug);
    // A frame indents the item, and keeps the layout of the menu, which
    // aligns the text of the button to the left.
    let row = egui::Frame::new()
        .inner_margin(egui::Margin {
            left: ITEM_INDENT,
            ..egui::Margin::ZERO
        })
        .show(ui, |ui| {
            // The button wraps its text at the width of `ui`.
            ui.set_max_width(width);
            widgets::styled_button(ui, id, example.title, Some(selected), button)
        });
    let response = row.inner;
    let rect = row.response.rect.expand2(egui::vec2(0.0, 3.0));
    let shape = if selected {
        // A bar of the accent color marks the open example.
        let bar = egui::Rect::from_min_size(
            rect.min + egui::vec2(0.0, 5.0),
            egui::vec2(3.0, rect.height() - 10.0),
        );
        egui::Shape::Vec(vec![
            egui::Shape::rect_filled(rect, 5, theme::ACCENT.gamma_multiply(0.1)),
            egui::Shape::rect_filled(bar, 1, theme::ACCENT),
        ])
    } else if response.hovered() {
        egui::Shape::rect_filled(rect, 5, theme::HOVER)
    } else {
        egui::Shape::Noop
    };
    ui.painter().set(background, shape);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// The title of an example above its summary.
fn example_text(example: &Example, selected: bool) -> LayoutJob {
    let mut job = LayoutJob::default();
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
