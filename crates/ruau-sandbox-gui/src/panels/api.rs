//! The Host API tab: the declarations of the host modules that a script can
//! call.

use egui::{Frame, Margin, RichText, Ui};
use egui_ruau::{
    CodeView,
    highlight::{self, Language},
};
use eguidev::{DevUiExt, WidgetMeta, WidgetRole, WidgetRoleMeta, WidgetValue};
use ruau_sandbox::host_declarations;

use crate::{highlight::code_theme, state::AppState, theme};

/// Shows the Host API tab.
pub fn show(ui: &mut Ui, state: &mut AppState) {
    let modules = host_declarations();
    ui.label(
        RichText::new(
            "The host gives a script these modules. Each one is Rust code with a Luau \
             declaration, and the checker types each call against the declaration.",
        )
        .color(theme::MUTED),
    );
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        for (index, (name, _)) in modules.iter().enumerate() {
            ui.dev_selectable_value(
                format!("api.module.{name}"),
                &mut state.api_module,
                index,
                *name,
            );
        }
    });
    ui.add_space(8.0);
    let Some((name, declaration)) = modules.get(state.api_module).or_else(|| modules.first())
    else {
        return;
    };
    let code_theme = code_theme();
    let highlights = highlight::highlight(declaration, Language::Luau);
    Frame::new()
        .fill(theme::EDITOR_BG)
        .corner_radius(4)
        .inner_margin(Margin::same(6))
        .show(ui, |ui| {
            let output = CodeView::new(("api.declaration", *name), declaration, &highlights)
                .theme(&code_theme)
                .show(ui);
            eguidev::track_response(
                "api.declaration",
                &output.response,
                WidgetMeta {
                    role: WidgetRoleMeta::Plain(WidgetRole::Label),
                    label: Some((*name).to_owned()),
                    value: Some(WidgetValue::Text((*declaration).to_owned())),
                    visible: ui.is_visible(),
                    ..WidgetMeta::default()
                },
            );
        });
}
