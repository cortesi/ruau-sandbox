//! egui frontend for the Ruau sandbox.

#[cfg(not(target_arch = "wasm32"))]
use std::{fs, path::PathBuf};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

#[cfg(not(target_arch = "wasm32"))]
use anyhow::Context;
#[cfg(not(target_arch = "wasm32"))]
use clap::Parser;
use egui::{CursorIcon, Margin, Rect, Sense, Ui, UiBuilder};
use eguidev::{
    DevMcp, FrameGuard, WidgetMeta, WidgetRole, WidgetRoleMeta, capture_layout, track_response,
};

#[cfg(not(target_arch = "wasm32"))]
mod automation;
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
        // The web build has no automation: its state holds a VM, and on
        // wasm32 a VM does not move between threads, as the handlers of
        // eguidev need.
        #[cfg(not(target_arch = "wasm32"))]
        let devmcp = automation::build_devmcp(enable_mcp, &state);
        #[cfg(target_arch = "wasm32")]
        let devmcp = DevMcp::new();
        Self {
            devmcp,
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
                if ctx.input_mut(|input| input.consume_shortcut(&panels::RUN_SHORTCUT)) {
                    state.run();
                }
                if let Some(wait) = state.tick(ctx.input(|input| input.time)) {
                    ctx.request_repaint_after(Duration::from_secs_f64(wait));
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

#[cfg(test)]
mod tests {
    #[cfg(not(target_arch = "wasm32"))]
    use std::{env, fs, path::Path, process};

    #[cfg(not(target_arch = "wasm32"))]
    use clap::Parser;

    use super::AppState;
    #[cfg(not(target_arch = "wasm32"))]
    use super::NativeArgs;
    use crate::state::{Play, Tab};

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
    fn play_runs_the_program_then_pauses_and_resumes_its_animation() {
        let animated = "--!strict\ncanvas.animate(function(time: number, delta: number) end)";
        let mut state = AppState::with_source(animated.to_string());
        assert_eq!(state.play_action(), Play::Run);

        state.play();
        assert_eq!(state.run_count, 1);
        assert_eq!(state.play_action(), Play::Pause);
        state.play();
        assert_eq!(state.play_action(), Play::Resume);
        state.play();
        assert_eq!(state.play_action(), Play::Pause);
        assert_eq!(state.run_count, 1, "pause and resume do not run again");

        // An edit pauses the animation, and play runs the edited sources.
        state.project.files[0].source = format!("{animated}\nprint(1)");
        state.source_changed();
        assert_eq!(state.play_action(), Play::Run);
        state.play();
        assert_eq!(state.run_count, 2);
        assert_eq!(state.play_action(), Play::Pause);
    }

    /// The frames that an animation plays when the app repaints `rate`
    /// times each second for ten seconds, each repaint up to `jitter`
    /// seconds early or late.
    fn frames_in_ten_seconds(rate: u32, jitter: f64) -> u64 {
        let animated = "--!strict\ncanvas.animate(function(time: number, delta: number) end)";
        let mut state = AppState::with_source(animated.to_string());
        state.play();
        for repaint in 0..rate * 10 {
            let offset = if repaint % 2 == 0 { jitter } else { -jitter };
            state.tick(1.0 + f64::from(repaint) / f64::from(rate) + offset);
        }
        state.playback.as_ref().expect("the run animates").frames
    }

    #[test]
    fn an_animation_plays_at_most_sixty_frames_each_second() {
        // The frame due at the end of the ten seconds can come with the last
        // repaint.
        let sixty_each_second = 600..=601;
        assert!(sixty_each_second.contains(&frames_in_ten_seconds(900, 0.0)));
        assert!(sixty_each_second.contains(&frames_in_ten_seconds(120, 0.0)));
        assert_eq!(frames_in_ten_seconds(30, 0.0), 300);
        // A display at 60 Hz plays a frame at each repaint, though its
        // repaints come a little early or late.
        assert_eq!(frames_in_ten_seconds(60, 0.0), 600);
        assert_eq!(frames_in_ten_seconds(60, 0.001), 600);
        assert!(sixty_each_second.contains(&frames_in_ten_seconds(120, 0.001)));
    }

    #[test]
    fn play_runs_a_program_without_an_animation_each_time() {
        let mut state = AppState::with_source("print(1)".to_string());
        state.play();
        assert_eq!(state.play_action(), Play::Run);
        state.play();
        assert_eq!(state.run_count, 2);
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
