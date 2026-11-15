//! egui frontend for the Ruau sandbox.

use std::sync::{Arc, Mutex};
#[cfg(not(target_arch = "wasm32"))]
use std::{fs, path::PathBuf};

#[cfg(not(target_arch = "wasm32"))]
use anyhow::Context;
#[cfg(not(target_arch = "wasm32"))]
use clap::Parser;
use egui::{CursorIcon, Margin, Rect, Sense, Ui, UiBuilder};
use eguidev::{
    DevMcp, DiagnosticError, FixtureError, FixtureResponse, FixtureSpec, FrameGuard, WidgetMeta,
    WidgetRole, WidgetRoleMeta, capture_layout, track_response,
};
#[cfg(all(not(target_arch = "wasm32"), feature = "devtools"))]
use eguidev_runtime::attach as attach_runtime;
use ruau_sandbox::{EXAMPLES, Severity, example};
use serde_json::{Value, json};

mod editor;
mod highlight;
mod layout;
mod panels;
mod share;
mod state;
mod statusbar;
mod theme;
mod topbar;
mod widgets;

use layout::SplitLayout;
pub use state::AppState;

/// Native window title.
pub const APP_TITLE: &str = "Ruau Sandbox";

/// Longest time that one frame of an animation covers, in seconds.
const MAX_FRAME_SECONDS: f64 = 0.1;

/// Identifier of the example with deliberate type errors.
const ERROR_EXAMPLE: &str = "type-errors";

/// The command line of the native app.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Parser)]
#[command(
    name = "ruau-sandbox-gui",
    version,
    about = "Edit, check, and run Luau in the Ruau sandbox."
)]
struct NativeArgs {
    /// Enable the embedded eguidev MCP runtime.
    #[arg(long = "dev-mcp")]
    enable_mcp: bool,
    /// Script file to load into the editor on startup.
    script: Option<PathBuf>,
}

#[cfg(not(target_arch = "wasm32"))]
impl NativeArgs {
    /// Reads the script that the command line names.
    fn load_source(&self) -> anyhow::Result<Option<String>> {
        self.script
            .as_ref()
            .map(|path| {
                fs::read_to_string(path)
                    .with_context(|| format!("failed to read script {}", path.display()))
            })
            .transpose()
    }
}

/// Root eframe application.
pub struct SandboxApp {
    /// The eguidev handle of the app.
    devmcp: DevMcp,
    /// The state that the UI and the eguidev fixtures share.
    state: Arc<Mutex<AppState>>,
    /// Width of the editor pane when a drag of the divider started.
    split_drag_start_width: Option<f32>,
}

impl SandboxApp {
    /// Construct the sandbox with its first example.
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::with_state(cc, false, AppState::default())
    }

    /// Construct the sandbox with what the fragment of a link names, or
    /// with its first example when the fragment names nothing.
    #[must_use]
    pub fn from_link(cc: &eframe::CreationContext<'_>, fragment: &str) -> Self {
        Self::with_state(cc, false, AppState::from_link(fragment))
    }

    /// Construct the sandbox with `state`, and with native automation when
    /// `enable_mcp` is set.
    fn with_state(cc: &eframe::CreationContext<'_>, enable_mcp: bool, state: AppState) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        // Under automation an animation waits for its step button, so that a
        // script sees the same frames each time.
        let mut state = state;
        state.set_autoplay(!enable_mcp);
        let state = Arc::new(Mutex::new(state));
        Self {
            devmcp: build_devmcp(enable_mcp, &state),
            state,
            split_drag_start_width: None,
        }
    }

    /// Shows the editor pane and the results pane, with the divider between
    /// them, in `rect`.
    fn show_workspace(&mut self, ui: &mut Ui, rect: Rect, state: &mut AppState) {
        if rect.width() <= 1.0 || rect.height() <= 1.0 {
            return;
        }
        let layout = SplitLayout::new(rect, state.split_ratio);
        if let Some(ratio) = self.show_split_divider(ui, &layout) {
            state.split_ratio = ratio;
        }

        ui.scope_builder(
            UiBuilder::new()
                .max_rect(layout.left_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                eguidev::container(ui, "layout.left_pane", |ui| {
                    editor::show(ui, state);
                });
            },
        );
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(layout.right_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                eguidev::container(ui, "layout.right_pane", |ui| {
                    panels::show(ui, state);
                });
            },
        );
    }

    /// Shows the divider. Returns the new split while the user drags it.
    fn show_split_divider(&mut self, ui: &Ui, layout: &SplitLayout) -> Option<f32> {
        let mut ratio = None;
        let response = ui
            .interact(
                layout.divider_rect,
                ui.scope_id().with("layout.divider"),
                Sense::drag(),
            )
            .on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal);
        if response.drag_started() {
            self.split_drag_start_width = Some(layout.left_width);
        }
        if response.dragged() {
            let start_width = self.split_drag_start_width.unwrap_or(layout.left_width);
            let delta_x = response
                .total_drag_delta()
                .unwrap_or_else(|| response.drag_delta())
                .x;
            ratio = Some(layout.ratio_for_left_width(start_width + delta_x));
            ui.ctx().request_repaint();
        }
        if response.drag_stopped() {
            self.split_drag_start_width = None;
        }

        let color = if response.dragged() || response.hovered() {
            theme::ACCENT
        } else {
            theme::DIVIDER
        };
        let line = Rect::from_center_size(
            layout.divider_rect.center(),
            egui::vec2(1.0, layout.divider_rect.height()),
        );
        ui.painter().rect_filled(line, 0.0, color);
        track_response(
            "layout.divider",
            &response,
            WidgetMeta {
                role: WidgetRoleMeta::Plain(WidgetRole::Separator),
                label: Some("pane divider".to_string()),
                layout: Some(capture_layout(ui, &response)),
                visible: ui.is_visible() && ui.is_rect_visible(response.rect),
                ..WidgetMeta::default()
            },
        );
        ratio
    }
}

impl eframe::App for SandboxApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let devmcp = self.devmcp.clone();
        let _guard = FrameGuard::new(&devmcp, &ctx);

        theme::apply(&ctx);

        egui::Frame::central_panel(ui.style())
            .fill(theme::BACKGROUND)
            .inner_margin(Margin {
                left: 14,
                right: 14,
                top: 10,
                bottom: 6,
            })
            .show(ui, |ui| {
                let state = Arc::clone(&self.state);
                let mut state = state.lock().expect("app state lock");
                if ctx.input_mut(|input| input.consume_shortcut(&topbar::RUN_SHORTCUT)) {
                    state.run();
                }
                // A playing animation runs one frame for each repaint. A
                // long gap between repaints, such as a hidden window, counts
                // as a short one.
                let delta = f64::from(ctx.input(|input| input.stable_dt)).min(MAX_FRAME_SECONDS);
                if state.tick(delta) {
                    ctx.request_repaint();
                }
                topbar::show(ui, &mut state);
                ui.add_space(4.0);

                let gap = ui.spacing().item_spacing.y;
                let workspace_height = (ui.available_height() - statusbar::HEIGHT - gap).max(0.0);
                let (_id, rect) =
                    ui.allocate_space(egui::vec2(ui.available_width(), workspace_height));
                self.show_workspace(ui, rect, &mut state);
                statusbar::show(ui, &state);
            });
    }
}

/// Run the native sandbox application.
#[cfg(not(target_arch = "wasm32"))]
pub fn run_native() -> anyhow::Result<()> {
    let args = NativeArgs::parse();
    let enable_mcp = args.enable_mcp;
    validate_devtools(enable_mcp)?;
    // A script from the command line runs at startup, as an example does.
    let state = args
        .load_source()?
        .map_or_else(AppState::default, |source| {
            let mut state = AppState::with_source(source);
            state.run();
            state
        });

    let native_options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([640.0, 420.0])
            .with_title(APP_TITLE),
        ..Default::default()
    };

    let mut state = Some(state);
    eframe::run_native(
        APP_TITLE,
        native_options,
        Box::new(move |cc| {
            let state = state.take().unwrap_or_default();
            Ok(Box::new(SandboxApp::with_state(cc, enable_mcp, state)))
        }),
    )
    .map_err(|err| anyhow::anyhow!(err.to_string()))
}

/// Refuses `--dev-mcp` in a build without the `devtools` feature.
#[cfg(not(target_arch = "wasm32"))]
fn validate_devtools(enable_mcp: bool) -> anyhow::Result<()> {
    #[cfg(not(feature = "devtools"))]
    if enable_mcp {
        anyhow::bail!("--dev-mcp requires building with `--features devtools`");
    }

    let _ = enable_mcp;
    Ok(())
}

/// Builds the eguidev handle: one fixture for each example, and a
/// diagnostic that describes the state.
fn build_devmcp(enable_mcp: bool, state: &Arc<Mutex<AppState>>) -> DevMcp {
    let state_for_handler = Arc::clone(state);
    let state_for_diagnostic = Arc::clone(state);
    let mut fixtures = vec![
        FixtureSpec::new("sandbox.default", "The first example, after its run.")
            .ready("editor.source"),
        FixtureSpec::new("sandbox.error", "The example with deliberate type errors.")
            .ready("problems.0"),
    ];
    for example in EXAMPLES {
        fixtures.push(
            FixtureSpec::new(
                format!("example.{}", example.slug),
                format!("The example `{}`, after its run.", example.title),
            )
            .ready("editor.source"),
        );
    }
    let devmcp = DevMcp::new()
        .fixtures(fixtures)
        .expect("hard-coded sandbox fixture specs are valid")
        .on_fixture_runtime(move |call| {
            let mut state = state_for_handler
                .lock()
                .map_err(|err| FixtureError::new("state_lock", err.to_string()))?;
            let slug = match call.name.as_str() {
                "sandbox.default" => EXAMPLES[0].slug,
                "sandbox.error" => ERROR_EXAMPLE,
                name => name.strip_prefix("example.").unwrap_or(name),
            };
            let example = example(slug).ok_or_else(|| {
                FixtureError::new("sandbox_fixture", format!("unknown fixture: {}", call.name))
            })?;
            // A fixture is a baseline: it also resets what an example load
            // keeps.
            let autoplay = state.autoplay;
            *state = AppState::from_example(example);
            state.set_autoplay(autoplay);
            Ok(FixtureResponse::new())
        })
        .expect("hard-coded sandbox fixture handler is unique")
        .diagnostic("sandbox.state", move || {
            let state = state_for_diagnostic
                .lock()
                .map_err(|err| DiagnosticError::new("state_lock", err.to_string()))?;
            Ok(sandbox_diagnostic(&state))
        })
        .expect("hard-coded sandbox diagnostic name is unique");

    #[cfg(all(not(target_arch = "wasm32"), feature = "devtools"))]
    if enable_mcp {
        return attach_runtime(devmcp);
    }

    let _ = enable_mcp;
    devmcp
}

/// Describes the state for smoke tests and failure bundles.
fn sandbox_diagnostic(state: &AppState) -> Value {
    let count = |severity: Severity| {
        state
            .analysis
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == severity)
            .count()
    };
    let last_run = state.last_run.as_ref().map(|record| {
        json!({
            "number": record.number,
            "ok": record.outcome.is_ok(),
            "started": record.outcome.stats.is_some(),
            "output_lines": record.outcome.output.len(),
            "returned": record.outcome.returned.len(),
            "canvas_commands": record.outcome.canvas.len(),
            "gas_spent": record.outcome.stats.map(|stats| stats.gas_spent),
            "failure": record.outcome.failure.as_ref().map(|failure| failure.message.clone()),
        })
    });
    json!({
        "example": state.example.map(|example| example.slug),
        "modified": state.modified,
        "modules": state
            .project
            .files
            .iter()
            .map(|file| file.name.clone())
            .collect::<Vec<_>>(),
        "active": state.active_file().name,
        "check": {
            "ok": state.analysis.is_ok(),
            "errors": count(Severity::Error),
            "warnings": count(Severity::Warning),
        },
        "last_run": last_run,
    })
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_arch = "wasm32"))]
    use std::{env, fs, path::Path, process};

    #[cfg(not(target_arch = "wasm32"))]
    use clap::Parser;

    use super::AppState;
    #[cfg(not(target_arch = "wasm32"))]
    use super::NativeArgs;
    use crate::state::Tab;

    #[test]
    fn app_state_checks_its_source_and_does_not_run_it() {
        let state = AppState::with_source("--!strict\nprint(missing)".to_string());

        assert!(!state.analysis.is_ok());
        assert!(state.last_run.is_none());
    }

    #[test]
    fn a_run_with_check_errors_shows_the_problems() {
        let mut state = AppState::with_source("--!strict\nprint(missing)".to_string());
        state.run();

        assert_eq!(state.tab, Tab::Problems);
        let record = state.last_run.as_ref().expect("the run is recorded");
        assert!(record.outcome.stats.is_none());
    }

    #[test]
    fn the_first_example_runs_at_startup() {
        let state = AppState::default();

        assert!(state.analysis.is_ok(), "{:?}", state.analysis.diagnostics);
        let record = state.last_run.as_ref().expect("the example ran");
        assert!(record.outcome.is_ok(), "{:?}", record.outcome.diagnostics);
        assert_eq!(state.tab, Tab::Output);
        assert!(!state.modified_since_run());
    }

    #[test]
    fn modules_are_added_and_removed_but_the_entry_module_stays() {
        let mut state = AppState::with_source("return 1".to_string());
        state.add_file();
        assert_eq!(state.active_file().name, "module1");
        assert!(state.analysis.is_ok(), "{:?}", state.analysis.diagnostics);
        state.remove_file(0);
        assert_eq!(state.project.files.len(), 2);
        state.remove_file(1);
        assert_eq!(state.project.files.len(), 1);
        assert_eq!(state.active_file().name, "main");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn native_args_parse_optional_script() {
        let args = NativeArgs::parse_from(["ruau-sandbox-gui", "--dev-mcp", "sample.luau"]);

        assert!(args.enable_mcp);
        assert_eq!(args.script.as_deref(), Some(Path::new("sample.luau")));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn native_args_load_source_from_script() -> anyhow::Result<()> {
        let source = "print(\"loaded\")\n";
        let path = env::temp_dir().join(format!("ruau-sandbox-script-load-{}.luau", process::id()));
        fs::write(&path, source)?;

        let args = NativeArgs {
            enable_mcp: false,
            script: Some(path.clone()),
        };
        let loaded_source = args.load_source()?;
        fs::remove_file(path)?;

        assert_eq!(loaded_source.as_deref(), Some(source));
        Ok(())
    }
}
