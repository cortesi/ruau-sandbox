//! Editor syntax colors and diagnostic marks, built on `egui-ruau` and
//! `ruau-highlight`.

use egui_ruau::{
    CodeTheme, LineMark, MarkStyle, Marks, Severity as MarkSeverity, SpanMark, highlight::Class,
};
use ruau_sandbox::{Diagnostic, Severity};

use crate::theme;

/// Builds the code theme of the sandbox from its palette.
#[must_use]
pub fn code_theme() -> CodeTheme {
    let font = theme::code_font();
    let mut code_theme = CodeTheme::dark(font.clone());
    // Room for the gas marks on the left of the numbers, and for the line
    // between the numbers and the text.
    code_theme.gutter_padding = 12;

    for (class, color) in [
        (Class::Keyword, theme::KEYWORD),
        (Class::Number, theme::NUMBER),
        (Class::Literal, theme::NUMBER),
        (Class::String, theme::STRING),
        (Class::Comment, theme::COMMENT),
        (Class::Builtin, theme::BUILTIN),
        (Class::Type, theme::TYPE),
        (Class::Function, theme::FUNCTION),
        (Class::Attribute, theme::BUILTIN),
        (Class::Name, theme::TEXT),
        (Class::Field, theme::TEXT),
        (Class::Key, theme::TEXT),
        (Class::Operator, theme::MUTED),
        (Class::Punctuation, theme::MUTED),
        (Class::Invalid, theme::BAD),
    ] {
        code_theme.set_class(class, color, font.clone());
    }

    code_theme.gutter_color = theme::GUTTER;
    code_theme.gutter_font = font;
    code_theme.selected_line_fill = theme::ACCENT.gamma_multiply(0.12);

    code_theme.set_mark_style(
        MarkSeverity::Error,
        MarkStyle {
            line_fill: theme::BAD.gamma_multiply(0.12),
            number_color: theme::BAD,
            underline: egui::Stroke::new(1.5, theme::BAD),
        },
    );
    code_theme.set_mark_style(
        MarkSeverity::Warning,
        MarkStyle {
            line_fill: theme::WARN.gamma_multiply(0.12),
            number_color: theme::WARN,
            underline: egui::Stroke::new(1.5, theme::WARN),
        },
    );
    code_theme
}

/// Converts diagnostics into editor marks: a fill for the line of each
/// diagnostic, and an underline for its span.
#[must_use]
pub fn diagnostics_to_marks<'a>(diagnostics: impl Iterator<Item = &'a Diagnostic>) -> Marks {
    let mut marks = Marks::default();
    for diagnostic in diagnostics {
        let severity = match diagnostic.severity {
            Severity::Error => MarkSeverity::Error,
            Severity::Warning => MarkSeverity::Warning,
        };
        let line = diagnostic.span.line.saturating_sub(1);
        marks.lines.push(LineMark { line, severity });
        marks.spans.push(SpanMark::one_based(
            diagnostic.span.line,
            diagnostic.span.column,
            diagnostic.span.len.max(1),
            severity,
        ));
    }
    marks
}

#[cfg(test)]
mod tests {
    use egui_ruau::highlight::{self, Language};
    use ruau_sandbox::{Project, analyze};

    use super::{code_theme, diagnostics_to_marks};
    use crate::theme;

    #[test]
    fn syntax_highlighting_classifies_luau_tokens() {
        let source = "local n = 42\nprint(\"value = \" .. n) -- output\n";
        let code_theme = code_theme();
        let marks = diagnostics_to_marks([].iter());
        let highlights = highlight::highlight(source, Language::Luau);
        let job = egui_ruau::layout_job(source, &highlights, &code_theme, &marks);
        let colors = job
            .sections
            .iter()
            .map(|section| section.format.color)
            .collect::<Vec<_>>();

        assert!(colors.contains(&theme::KEYWORD));
        assert!(colors.contains(&theme::NUMBER));
        assert!(colors.contains(&theme::STRING));
        assert!(colors.contains(&theme::BUILTIN));
        assert!(colors.contains(&theme::COMMENT));
    }

    #[test]
    fn diagnostics_mark_error_lines() {
        let source = "--!strict\nprint(missing)";
        let code_theme = code_theme();
        let analysis = analyze(&Project::single(source));
        let marks = diagnostics_to_marks(analysis.diagnostics.iter());
        let highlights = highlight::highlight(source, Language::Luau);
        let job = egui_ruau::layout_job(source, &highlights, &code_theme, &marks);

        assert_eq!(job.text, source, "layout must reconstruct the source");
        assert!(
            job.sections
                .iter()
                .any(|section| section.format.background != egui::Color32::TRANSPARENT),
            "error line should have a background tint"
        );
        assert!(
            job.sections
                .iter()
                .any(|section| section.format.underline != egui::Stroke::NONE),
            "error span should be underlined"
        );
    }
}
