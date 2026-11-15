//! The editor pane: the tabs of the modules, and the source of the active
//! module with line numbers, diagnostic marks, gas marks, and type hovers.

use std::sync::Arc;

use egui::{
    Align, Frame, Galley, Margin, Pos2, Rect, RichText, Stroke, TextBuffer, TextEdit, TextStyle,
    Ui,
    text::{CCursor, CCursorRange},
    text_edit::TextEditOutput,
};
use egui_ruau::{CodeTheme, Marks, highlight::Language};
use eguidev::{
    DevUiExt, WidgetMeta, WidgetRole, WidgetRoleMeta, WidgetValue, capture_layout_with_galley,
    take_widget_value_override, track_response,
};
use ruau_sandbox::{Analysis, Diagnostic, Severity};

use crate::{
    highlight,
    state::{AppState, GasMarks, Tab},
    theme,
    widgets::{self, Badge},
};

/// Space on each side of the line numbers.
const GUTTER_PADDING: f32 = 10.0;

/// Width of the gas mark beside a line number.
const GAS_MARK_WIDTH: f32 = 3.0;

/// What `show_text` needs besides the source.
struct TextContext<'a> {
    /// Name of the active module.
    file: &'a str,
    /// Syntax colors.
    code_theme: &'a CodeTheme,
    /// Diagnostic marks of the active module.
    marks: &'a Marks,
    /// The analysis of the project.
    analysis: &'a Analysis,
    /// Gas of the last run, for the marks in the gutter.
    gas: &'a GasMarks,
    /// One-based line that the editor must show.
    jump: Option<usize>,
}

/// Shows the editor pane.
pub fn show(ui: &mut Ui, state: &mut AppState) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        show_tabs(ui, state);
        widgets::tab_rule(ui);
        Frame::new().fill(theme::EDITOR_BG).show(ui, |ui| {
            show_source(ui, state);
        });
    });
}

/// Shows one tab for each module, and the buttons that add and remove a
/// module.
fn show_tabs(ui: &mut Ui, state: &mut AppState) {
    let mut select = None;
    let mut add = false;
    let mut remove = None;
    let mut open_gas = false;
    eguidev::container(ui, "editor.tabs", |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (index, file) in state.project.files.iter().enumerate() {
                let errors = state
                    .analysis
                    .file_diagnostics(&file.name)
                    .filter(|diagnostic| diagnostic.severity == Severity::Error)
                    .count();
                let badge = (errors > 0).then(|| Badge {
                    text: errors.to_string(),
                    color: theme::BAD,
                });
                let response = widgets::tab_button(
                    ui,
                    &format!("editor.tab.{}", file.name),
                    &file.display_name(),
                    index == state.active,
                    badge,
                );
                if response.clicked() {
                    select = Some(index);
                }
            }
            ui.add_space(4.0);
            let add_button = egui::Button::new(RichText::new("+").color(theme::MUTED)).frame(false);
            if widgets::styled_button(ui, "editor.tab.add", "add module", None, add_button)
                .on_hover_text("Add a module")
                .clicked()
            {
                add = true;
            }
            if state.active > 0 {
                let name = state.active_file().display_name();
                let remove_button =
                    egui::Button::new(RichText::new("×").color(theme::MUTED)).frame(false);
                if widgets::styled_button(
                    ui,
                    "editor.tab.remove",
                    "remove module",
                    None,
                    remove_button,
                )
                .on_hover_text(format!("Remove {name}"))
                .clicked()
                {
                    remove = Some(state.active);
                }
            }
            if !state.gas_marks(&state.active_file().name).lines.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if show_gas_legend(ui) {
                        open_gas = true;
                    }
                });
            }
        });
    });
    if open_gas {
        state.tab = Tab::Gas;
    }
    if let Some(index) = select {
        state.set_active(index);
    }
    if add {
        state.add_file();
    }
    if let Some(index) = remove {
        state.remove_file(index);
    }
}

/// Shows the legend of the gas marks in the gutter: the colors from a cheap
/// line to the most expensive one, and a link to the Gas tab. Returns
/// whether the user clicked the link.
fn show_gas_legend(ui: &mut Ui) -> bool {
    const STEPS: usize = 6;
    ui.spacing_mut().item_spacing.x = 6.0;
    let clicked = ui
        .dev_link(
            "editor.gas_legend",
            RichText::new("gas per line").color(theme::MUTED).small(),
        )
        .on_hover_text(
            "The mark beside each line number shows the gas that the line spent in the last \
             run, from cheap to expensive. Select to open the Gas tab.",
        )
        .clicked();
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(GAS_MARK_WIDTH * 2.0 * STEPS as f32, 8.0),
        egui::Sense::hover(),
    );
    // The layout runs right to left, and the colors run left to right.
    let step = rect.width() / STEPS as f32;
    for index in 0..STEPS {
        let cell = Rect::from_min_size(
            egui::pos2(rect.left() + step * index as f32, rect.top()),
            egui::vec2(step - 1.0, rect.height()),
        );
        let fraction = index as f32 / (STEPS - 1) as f32;
        ui.painter().rect_filled(cell, 1, theme::heat(fraction));
    }
    clicked
}

/// Shows the source of the active module in a scroll area.
fn show_source(ui: &mut Ui, state: &mut AppState) {
    let file = state.active_file().name.clone();
    let mut changed = false;
    if let Some(WidgetValue::Text(source)) = take_widget_value_override(ui, "editor.source") {
        state.project.files[state.active].source = source;
        changed = true;
    }

    let code_theme = highlight::code_theme();
    let marks = highlight::diagnostics_to_marks(state.analysis.file_diagnostics(&file));
    let gas = state.gas_marks(&file);
    let jump = state
        .jump
        .take_if(|jump| jump.file == file)
        .map(|jump| jump.line);
    let context = TextContext {
        file: &file,
        code_theme: &code_theme,
        marks: &marks,
        analysis: &state.analysis,
        gas: &gas,
        jump,
    };
    let mut layouter = egui_ruau::layouter(&code_theme, Language::Luau, &marks);
    let height = ui.available_height().max(0.0);
    let source = &mut state.project.files[state.active].source;
    let (response, cursor) = state
        .editor_scroll
        .show_viewport(
            egui::ScrollArea::vertical()
                .id_salt("editor.scroll")
                .auto_shrink([false, false])
                .max_height(height)
                .min_scrolled_height(height),
            ui,
            "editor.scroll",
            |ui, viewport| {
                ui.set_min_width(ui.available_width());
                show_text(ui, source, viewport, &context, &mut layouter)
            },
        )
        .inner;

    state.cursor = cursor;
    if changed || response.changed() {
        state.source_changed();
    }
}

/// Shows the text editor with its gutter. Returns the response of the
/// editor, and the one-based line and column of its text cursor.
fn show_text(
    ui: &mut Ui,
    source: &mut String,
    viewport: Rect,
    context: &TextContext<'_>,
    layouter: &mut dyn FnMut(&Ui, &dyn TextBuffer, f32) -> Arc<Galley>,
) -> (egui::Response, Option<(usize, usize)>) {
    let line_count = source.lines().count().max(1);
    let digits = line_count.max(10).to_string().len();
    let glyph_width = ui.fonts_mut(|fonts| fonts.glyph_width(&context.code_theme.gutter_font, '0'));
    let gutter_width = (digits as f32).mul_add(glyph_width, GUTTER_PADDING * 2.0);
    // The fields of `Margin` are `i8`. Round the width up so that the gutter
    // is never too narrow, and paint the chrome from the rounded value so
    // that it lines up with the text.
    let gutter_margin = gutter_width.ceil().clamp(0.0, 127.0) as i8;
    let gutter_width = f32::from(gutter_margin);

    let output = ui
        .allocate_ui_with_layout(
            egui::vec2(ui.available_width(), viewport.height()),
            egui::Layout::centered_and_justified(egui::Direction::TopDown),
            |ui| {
                TextEdit::multiline(source)
                    .id_salt(("editor.source", context.file))
                    .font(TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .desired_rows(1)
                    .code_editor()
                    .frame(Frame::NONE.inner_margin(Margin {
                        left: gutter_margin + 6,
                        right: 8,
                        top: 6,
                        bottom: 6,
                    }))
                    .layouter(layouter)
                    .show(ui)
            },
        )
        .inner;
    let response = output.response.response.clone();

    let lines = line_rows(&output);
    paint_gutter_chrome(ui, &output, gutter_width);
    paint_gas_marks(ui, &output, &lines, context);
    egui_ruau::paint_gutter(ui, &output, context.code_theme, context.marks);

    if let Some(line) = context.jump {
        show_line(ui, &output, &lines, source, line);
    }
    if let Some(pointer) = response.hover_pos()
        && pointer.x < response.rect.min.x + gutter_width
        && let Some(text) = gas_hover(context, &lines, pointer)
    {
        eguidev::publish_rect_meta(
            ui,
            "editor.gas_hover",
            Rect::from_center_size(pointer, egui::Vec2::splat(2.0)),
            WidgetMeta {
                role: WidgetRoleMeta::Plain(WidgetRole::Label),
                label: Some("gas".to_owned()),
                value: Some(WidgetValue::Text(text.clone())),
                visible: true,
                ..WidgetMeta::default()
            },
        );
        response.clone().on_hover_ui_at_pointer(|ui| {
            ui.label(text);
        });
    }
    if let Some(pointer) = response.hover_pos()
        && let Some(hover) = hover_at(context, &output, source, pointer)
    {
        // Automation reads what the tooltip says from this record: a tooltip
        // is in its own layer, and shows only after a delay.
        eguidev::publish_rect_meta(
            ui,
            "editor.hover",
            Rect::from_center_size(pointer, egui::Vec2::splat(2.0)),
            WidgetMeta {
                role: WidgetRoleMeta::Plain(WidgetRole::Label),
                label: Some("hover".to_owned()),
                value: Some(WidgetValue::Text(hover.text())),
                visible: true,
                ..WidgetMeta::default()
            },
        );
        response.clone().on_hover_ui_at_pointer(|ui| {
            show_hover(ui, &hover);
        });
    }

    let cursor = output
        .cursor_range
        .map(|range| line_and_column(source, range.primary.index.0));
    track_response(
        "editor.source",
        &response,
        WidgetMeta {
            role: WidgetRoleMeta::TextEdit {
                multiline: true,
                password: false,
            },
            label: Some(context.file.to_owned()),
            value: Some(WidgetValue::Text(source.clone())),
            layout: Some(capture_layout_with_galley(ui, &response, &output.galley)),
            visible: ui.is_visible() && ui.is_rect_visible(response.rect),
            ..WidgetMeta::default()
        },
    );
    (response, cursor)
}

/// The screen rectangle of the first row of each line of the editor.
fn line_rows(output: &TextEditOutput) -> Vec<Rect> {
    let mut lines = Vec::new();
    let mut starts_line = true;
    for row in &output.galley.rows {
        if starts_line {
            lines.push(row.rect().translate(output.galley_pos.to_vec2()));
        }
        starts_line = row.ends_with_newline;
    }
    lines
}

/// Paints the background of the gutter, and the line beside it.
fn paint_gutter_chrome(ui: &Ui, output: &TextEditOutput, gutter_width: f32) {
    let editor_rect = output.response.response.rect;
    let gutter_rect = Rect::from_min_max(
        editor_rect.min,
        egui::pos2(editor_rect.min.x + gutter_width, editor_rect.max.y),
    );
    let painter = ui.painter();
    painter.rect_filled(gutter_rect, 0.0, theme::EDITOR_BG);
    painter.vline(
        gutter_rect.max.x,
        gutter_rect.y_range(),
        Stroke::new(1.0, theme::DIVIDER.gamma_multiply(0.7)),
    );
}

/// Paints a mark in the gutter beside each line that spent gas in the last
/// run. The mark is brighter for a line that spent more.
fn paint_gas_marks(ui: &Ui, output: &TextEditOutput, lines: &[Rect], context: &TextContext<'_>) {
    if context.gas.peak == 0 {
        return;
    }
    // The marks are at the left edge of the gutter, clear of the numbers.
    let left = output.response.response.rect.min.x + 3.0;
    for (line, gas) in &context.gas.lines {
        let Some(row) = line.checked_sub(1).and_then(|index| lines.get(index)) else {
            continue;
        };
        // The square root keeps a cheap line visible beside a hot loop.
        let fraction = (*gas as f32 / context.gas.peak as f32).sqrt();
        let mark = Rect::from_min_max(
            egui::pos2(left, row.top() + 1.0),
            egui::pos2(left + GAS_MARK_WIDTH, row.bottom() - 1.0),
        );
        ui.painter().rect_filled(mark, 1, theme::heat(fraction));
    }
}

/// What the gutter says for the line under `pointer`: the gas that the
/// line spent in the last run, and its share of the run.
fn gas_hover(context: &TextContext<'_>, lines: &[Rect], pointer: Pos2) -> Option<String> {
    let index = lines
        .iter()
        .position(|row| row.y_range().contains(pointer.y))?;
    let gas = *context.gas.lines.get(&(index + 1))?;
    let share = gas as f64 * 100.0 / context.gas.total.max(1) as f64;
    Some(format!(
        "{} gas on this line in the last run ({share:.1}% of the run)",
        widgets::grouped(gas)
    ))
}

/// Scrolls to the one-based `line`, and puts the text cursor at its start.
fn show_line(ui: &Ui, output: &TextEditOutput, lines: &[Rect], source: &str, line: usize) {
    let Some(row) = line.checked_sub(1).and_then(|index| lines.get(index)) else {
        return;
    };
    ui.scroll_to_rect(*row, Some(Align::Center));
    let chars = source
        .split_inclusive('\n')
        .take(line - 1)
        .map(|text| text.chars().count())
        .sum::<usize>();
    let response = &output.response.response;
    let mut state = output.state.clone();
    state
        .cursor
        .set_char_range(Some(CCursorRange::one(CCursor::new(chars))));
    state.store(ui.ctx(), response.id);
    response.request_focus();
}

/// What the editor shows for the character under the pointer.
struct Hover<'a> {
    /// The diagnostics whose spans hold the character.
    diagnostics: Vec<&'a Diagnostic>,
    /// The binding or the type of the expression at the character.
    type_text: Option<String>,
}

impl Hover<'_> {
    /// The lines of the tooltip, as one text.
    fn text(&self) -> String {
        self.diagnostics
            .iter()
            .map(|diagnostic| diagnostic.message.as_str())
            .chain(self.type_text.as_deref())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// The diagnostics and the type at the character under `pointer`.
fn hover_at<'a>(
    context: &TextContext<'a>,
    output: &TextEditOutput,
    source: &str,
    pointer: Pos2,
) -> Option<Hover<'a>> {
    let local = pointer - output.galley_pos;
    let cursor = output.galley.cursor_from_pos(local);
    let gap = output.galley.pos_from_cursor(cursor);
    if local.y < gap.top() || local.y > gap.bottom() {
        return None;
    }
    // The cursor is the gap between two characters that is nearest to the
    // pointer. The character under the pointer is on the side of the gap
    // that the pointer is on.
    let index = if local.x < gap.left() {
        cursor.index.0.checked_sub(1)?
    } else {
        cursor.index.0
    };
    let character = source.chars().nth(index)?;
    if character.is_whitespace() {
        return None;
    }
    let left = output.galley.pos_from_cursor(CCursor::new(index)).left();
    let right = output
        .galley
        .pos_from_cursor(CCursor::new(index + 1))
        .left();
    if right > left && !(left..=right).contains(&local.x) {
        return None;
    }

    let (line, column) = line_and_byte_column(source, index);
    let diagnostics = context
        .analysis
        .file_diagnostics(context.file)
        .filter(|diagnostic| {
            let span = diagnostic.span;
            span.line == line && (span.column..span.column + span.len.max(1)).contains(&column)
        })
        .collect::<Vec<_>>();
    let type_text = context.analysis.hover(context.file, line, column);
    (!diagnostics.is_empty() || type_text.is_some()).then_some(Hover {
        diagnostics,
        type_text,
    })
}

/// Shows the content of a hover tooltip.
fn show_hover(ui: &mut Ui, hover: &Hover<'_>) {
    ui.set_max_width(520.0);
    for diagnostic in &hover.diagnostics {
        let color = match diagnostic.severity {
            Severity::Error => theme::BAD,
            Severity::Warning => theme::WARN,
        };
        ui.label(RichText::new(&diagnostic.message).color(color));
    }
    if let Some(type_text) = &hover.type_text {
        ui.label(RichText::new(type_text).monospace().color(theme::TEXT));
    }
}

/// The one-based line and the one-based character column of the character
/// at `char_index` of `source`.
fn line_and_column(source: &str, char_index: usize) -> (usize, usize) {
    let mut line = 1;
    let mut column = 1;
    for character in source.chars().take(char_index) {
        if character == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}

/// The one-based line and the one-based byte column of the character at
/// `char_index` of `source`. Ruau counts columns in bytes.
fn line_and_byte_column(source: &str, char_index: usize) -> (usize, usize) {
    let mut line = 1;
    let mut column = 1;
    for character in source.chars().take(char_index) {
        if character == '\n' {
            line += 1;
            column = 1;
        } else {
            column += character.len_utf8();
        }
    }
    (line, column)
}

#[cfg(test)]
mod tests {
    use super::{line_and_byte_column, line_and_column};

    #[test]
    fn positions_count_lines_and_columns_from_one() {
        let source = "ab\ncd";
        assert_eq!(line_and_column(source, 0), (1, 1));
        assert_eq!(line_and_column(source, 2), (1, 3));
        assert_eq!(line_and_column(source, 3), (2, 1));
        assert_eq!(line_and_column(source, 4), (2, 2));
    }

    #[test]
    fn byte_columns_count_the_bytes_of_wide_characters() {
        let source = "-- é\nx = \"µ\" .. y";
        assert_eq!(line_and_column(source, 4), (1, 5));
        assert_eq!(line_and_byte_column(source, 4), (1, 6));
        // `y` follows a two-byte character on the second line.
        assert_eq!(line_and_column(source, 16), (2, 12));
        assert_eq!(line_and_byte_column(source, 16), (2, 13));
    }
}
