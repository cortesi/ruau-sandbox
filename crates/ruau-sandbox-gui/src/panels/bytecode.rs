//! The Bytecode tab: the listing of the bytecode of the active module.

use egui::{Frame, Margin, RichText, Ui};
use eguidev::{DevUiExt, WidgetRole, WidgetRoleMeta, WidgetValue};

use crate::{state::AppState, theme};

/// Shows the Bytecode tab.
pub fn show(ui: &mut Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{} at", state.active_file().display_name())).color(theme::MUTED),
        );
        for level in 0..=2_u8 {
            ui.dev_selectable_value(
                format!("bytecode.level.{level}"),
                &mut state.optimization_level,
                level,
                format!("O{level}"),
            )
            .on_hover_text(match level {
                0 => "No optimization",
                1 => "The default: constant folding and inlining of builtins",
                _ => "Also inlines functions and unrolls loops",
            });
        }
    });
    ui.add_space(8.0);

    let listing = match state.listing() {
        Ok(listing) => listing.clone(),
        Err(diagnostic) => {
            ui.dev_label(
                "bytecode.error",
                RichText::new(format!(
                    "The module does not compile: {} (line {})",
                    diagnostic.message, diagnostic.span.line
                ))
                .color(theme::BAD),
            );
            return;
        }
    };
    Frame::new()
        .fill(theme::EDITOR_BG)
        .corner_radius(4)
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            egui::ScrollArea::both()
                .id_salt("bytecode.scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    eguidev::track_widget_with_meta(
                        ui,
                        "bytecode.text",
                        WidgetRoleMeta::Plain(WidgetRole::Label),
                        Some("bytecode".to_owned()),
                        Some(WidgetValue::Text(listing.clone())),
                        |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(listing.as_str())
                                        .monospace()
                                        .color(theme::TEXT),
                                )
                                .extend(),
                            )
                        },
                    );
                });
        });
}
