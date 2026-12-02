//! The eguidev automation of the native app: one fixture for each example,
//! and a diagnostic that describes the state.

use std::sync::{Arc, Mutex};

use eguidev::{DevMcp, DiagnosticError, FixtureError, FixtureParam, FixtureResponse, FixtureSpec};
#[cfg(feature = "devtools")]
use eguidev_runtime::attach as attach_runtime;
use ruau_sandbox::{EXAMPLES, Severity, example};
use serde_json::{Value, json};

use crate::state::AppState;

/// Identifier of the example with deliberate type errors.
const ERROR_EXAMPLE: &str = "type-errors";

/// The fixture param that shows wall-clock times.
const TIMES_PARAM: &str = "times";

/// Builds the eguidev handle: one fixture for each example, and a
/// diagnostic that describes the state.
pub fn build_devmcp(enable_mcp: bool, state: &Arc<Mutex<AppState>>) -> DevMcp {
    let state_for_handler = Arc::clone(state);
    let state_for_diagnostic = Arc::clone(state);
    let mut fixtures = vec![
        fixture(
            "sandbox.default",
            "The first example, after its run.",
            "editor.source",
        ),
        fixture(
            "sandbox.error",
            "The example with deliberate type errors.",
            "problems.0",
        ),
    ];
    for example in EXAMPLES {
        fixtures.push(fixture(
            format!("example.{}", example.slug),
            format!("The example `{}`, after its run.", example.title),
            "editor.source",
        ));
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
            state.show_times = call.params.bool(TIMES_PARAM);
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

    #[cfg(feature = "devtools")]
    if enable_mcp {
        return attach_runtime(devmcp);
    }

    let _ = enable_mcp;
    devmcp
}

/// A fixture that is ready when `ready` shows, and that takes the param
/// that shows wall-clock times.
fn fixture(name: impl Into<String>, description: impl Into<String>, ready: &str) -> FixtureSpec {
    FixtureSpec::new(name, description).ready(ready).param(
        FixtureParam::bool(
            TIMES_PARAM,
            "Show the wall-clock time of the check and of a run. A screenshot turns it off, so \
             that each capture shows the same text.",
        )
        .default(true),
    )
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
