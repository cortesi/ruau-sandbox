//! Execution of a project on a metered Ruau VM.

use std::{
    cmp::Reverse,
    fmt,
    sync::{Arc, Mutex},
};

use ruau::{
    bytecode::{CompileError, CompileOptions, disassembly::disassemble_chunk},
    source::{ModuleId, Source, SourceMetadata},
    surface::{PrepareGraphError, PreparedRunError, VmConfig},
    vm::{
        Ambient, CallOptions, ExecError, Limits, PrintSink, SinkQuota, StashedClosure,
        TracebackFrame, Vm,
    },
};

use crate::{
    analysis::diagnostics_from_graph,
    canvas::{CanvasLog, DrawCommand},
    diagnostic::{Diagnostic, SourceSpan, diagnostics_are_ok},
    host::Host,
    project::{ENTRY_MODULE, Project, module_name},
    value::render_value,
};

/// Bytes of `print` output that one run keeps.
const PRINT_MAX_BYTES: usize = 64 * 1024;

/// Calls of `print` that one run keeps.
const PRINT_MAX_CALLS: usize = 1024;

/// Resource budget of one run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunLimits {
    /// Work budget, in gas units.
    pub gas: u64,
    /// Memory budget of the VM, in bytes.
    pub memory_bytes: usize,
}

impl Default for RunLimits {
    fn default() -> Self {
        Self {
            gas: 50_000_000,
            memory_bytes: 32 * 1024 * 1024,
        }
    }
}

/// Resources that one run used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunStats {
    /// Gas units that the run spent.
    pub gas_spent: u64,
    /// Peak of the memory that the VM charged, in bytes.
    pub peak_memory_bytes: usize,
    /// The budget of the run.
    pub limits: RunLimits,
}

/// Gas that a run spent at one source line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GasLine {
    /// Name of the module, when the charge has a source site.
    pub file: Option<String>,
    /// One-based line number.
    pub line: Option<usize>,
    /// Name of the function, when it has one.
    pub function: Option<String>,
    /// Gas units charged to the line.
    pub gas: u64,
}

/// One frame of the traceback of a runtime error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Name of the module, or the chunk name of a frame outside the project.
    pub file: String,
    /// One-based line number.
    pub line: Option<usize>,
    /// Name of the function, when it has one.
    pub function: Option<String>,
}

/// A runtime error that ended a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeFailure {
    /// Message of the error.
    pub message: String,
    /// Frames of the traceback, innermost first.
    pub traceback: Vec<Frame>,
}

/// Result of one run of a project.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunOutcome {
    /// Diagnostics that stopped the run before it started, or the runtime
    /// error that ended it.
    pub diagnostics: Vec<Diagnostic>,
    /// Lines that the script printed.
    pub output: Vec<String>,
    /// Values that the entry module returned, rendered as Luau.
    pub returned: Vec<String>,
    /// The runtime error that ended the run.
    pub failure: Option<RuntimeFailure>,
    /// Resources that the run used. `None` when the run did not start.
    pub stats: Option<RunStats>,
    /// Gas by source line, largest first.
    pub gas_profile: Vec<GasLine>,
    /// Drawing commands of the `canvas` host module.
    pub canvas: Vec<DrawCommand>,
}

impl RunOutcome {
    /// Whether the run ended without an error.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        diagnostics_are_ok(&self.diagnostics)
    }

    /// An outcome for a run that did not start.
    fn rejected(diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            diagnostics,
            ..Self::default()
        }
    }
}

/// A program whose script gave the host a function to call for each frame
/// of an animation. It holds the VM of the run, with the state of the
/// script.
pub struct Animation {
    /// The VM that ran the script.
    vm: Vm,
    /// The function that the script gave to `canvas.animate`.
    frame: StashedClosure,
    /// The drawing commands of the `canvas` host module.
    canvas: CanvasLog,
    /// The project that the VM runs.
    project: Project,
    /// Memory budget of the VM, in bytes.
    memory_bytes: usize,
}

impl fmt::Debug for Animation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Animation").finish_non_exhaustive()
    }
}

/// What one frame of an animation did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FrameOutcome {
    /// Lines that the frame printed.
    pub output: Vec<String>,
    /// Gas units that the frame spent.
    pub gas_spent: u64,
    /// Whether the gas budget of the frame ended it.
    pub out_of_gas: bool,
    /// Peak of the memory that the VM charged since it started, in bytes.
    pub peak_memory_bytes: usize,
    /// Gas of the frame by source line, largest first.
    pub gas_profile: Vec<GasLine>,
    /// Drawing commands on the canvas after the frame.
    pub canvas: Vec<DrawCommand>,
    /// The runtime error that ended the frame. A frame that its gas budget
    /// ended has none.
    pub failure: Option<RuntimeFailure>,
    /// The diagnostic that marks the runtime error.
    pub diagnostic: Option<Diagnostic>,
}

impl Animation {
    /// Calls the function of the animation for one frame, `time` seconds
    /// after the animation began and `delta` seconds after the frame before,
    /// with a budget of `gas` units.
    pub fn frame(&mut self, time: f64, delta: f64, gas: u64) -> FrameOutcome {
        let mut limits = Limits::metered(gas, self.memory_bytes);
        limits.gas_profile = true;
        let prints = Arc::new(Mutex::new(Vec::<String>::new()));
        let options = CallOptions::new()
            .limits(limits)
            .print_sink_with_quota(print_sink(Arc::clone(&prints)), print_quota());
        let frame = &self.frame;
        // A script error comes back from the protected call, with its
        // traceback. An error that a script cannot catch, such as the end of
        // the gas budget, ends the step.
        let mut failure = None;
        let result = self.vm.step_with(&options, |scope| {
            let function = scope.fetch_function(frame)?;
            if let Err(error) = scope.call_protected::<_, ()>(function, (time, delta))? {
                failure = Some(RuntimeFailure {
                    message: error.message(scope),
                    traceback: error.frames().iter().map(self::frame).collect(),
                });
            }
            Ok(())
        });

        let gas_spent = self.vm.gas_spent();
        if let Err(error) = result {
            failure = Some(RuntimeFailure {
                message: error.message().to_owned(),
                traceback: Vec::new(),
            });
        }
        // The end of the budget is not an error of the script: the host
        // stops the animation, and can give it more gas.
        let out_of_gas = failure.is_some() && gas_spent >= gas;
        if out_of_gas {
            failure = None;
        }
        FrameOutcome {
            output: prints
                .lock()
                .map(|prints| prints.clone())
                .unwrap_or_default(),
            gas_spent,
            out_of_gas,
            peak_memory_bytes: self.vm.peak_heap_bytes(),
            gas_profile: gas_profile(&self.vm),
            canvas: self.canvas.snapshot(),
            diagnostic: failure
                .as_ref()
                .map(|failure| diagnostic_from_failure(&self.project, failure)),
            failure,
        }
    }
}

/// Checks `project`, compiles it, and runs its entry module within `limits`.
/// An animation that the script started is dropped.
#[must_use]
pub fn run(project: &Project, limits: RunLimits) -> RunOutcome {
    start(project, limits).0
}

/// Checks `project`, compiles it, and runs its entry module within `limits`.
/// Returns the animation that the script started with `canvas.animate`, when
/// the run ended without an error.
#[must_use]
pub fn start(project: &Project, limits: RunLimits) -> (RunOutcome, Option<Animation>) {
    let entry_error = |message: String| {
        let diagnostic = Diagnostic::error(ENTRY_MODULE, SourceSpan::start(), message);
        (RunOutcome::rejected(vec![diagnostic]), None)
    };
    let Some(entry) = project.entry() else {
        return entry_error("the project has no module".to_owned());
    };
    let host = match Host::new(project) {
        Ok(host) => host,
        Err(message) => return entry_error(message),
    };
    let source = Source::text(ModuleId::new(entry.name.as_str()), entry.source.as_str())
        .with_metadata(SourceMetadata::new(entry.display_name()));
    let prepared = match host.surface.prepare_graph_ready(source) {
        Ok(prepared) => prepared,
        Err(error) => {
            let diagnostics = diagnostics_from_prepare_error(project, &error);
            return (RunOutcome::rejected(diagnostics), None);
        }
    };

    let mut vm_limits = Limits::metered(limits.gas, limits.memory_bytes);
    vm_limits.gas_profile = true;
    let config = VmConfig::untrusted(Ambient::deterministic(0), vm_limits);
    let mut vm = match host.surface.vm_builder(&config).build() {
        Ok(vm) => vm,
        Err(error) => return entry_error(format!("failed to build the Ruau VM: {error}")),
    };

    let prints = Arc::new(Mutex::new(Vec::<String>::new()));
    let options =
        CallOptions::new().print_sink_with_quota(print_sink(Arc::clone(&prints)), print_quota());
    let result = prepared.run_with_options(&mut vm, options);

    let mut outcome = RunOutcome {
        output: prints
            .lock()
            .map(|prints| prints.clone())
            .unwrap_or_default(),
        stats: Some(RunStats {
            gas_spent: vm.gas_spent(),
            peak_memory_bytes: vm.peak_heap_bytes(),
            limits,
        }),
        gas_profile: gas_profile(&vm),
        canvas: host.canvas.snapshot(),
        ..RunOutcome::default()
    };
    match result {
        Ok(values) => outcome.returned = values.iter().map(render_value).collect(),
        Err(PreparedRunError::Load(error)) => outcome.diagnostics.push(Diagnostic::error(
            ENTRY_MODULE,
            SourceSpan::start(),
            format!("load failed: {error}"),
        )),
        Err(PreparedRunError::Exec(error)) => {
            let failure = runtime_failure(&error);
            outcome
                .diagnostics
                .push(diagnostic_from_failure(project, &failure));
            outcome.failure = Some(failure);
        }
    }
    let animation = host
        .frame
        .take()
        .filter(|_| outcome.is_ok())
        .map(|frame| Animation {
            vm,
            frame,
            canvas: host.canvas,
            project: project.clone(),
            memory_bytes: limits.memory_bytes,
        });
    (outcome, animation)
}

/// The quota of `print` output of one call into the VM.
fn print_quota() -> SinkQuota {
    SinkQuota {
        max_bytes: Some(PRINT_MAX_BYTES),
        max_calls: Some(PRINT_MAX_CALLS),
    }
}

/// The bytecode listing of the module named `file`, compiled at
/// `optimization_level`.
///
/// # Errors
/// Returns the compile error when the module does not compile.
pub fn disassemble(
    project: &Project,
    file: &str,
    optimization_level: u8,
) -> Result<String, Diagnostic> {
    let error = |message: String| Diagnostic::error(file, SourceSpan::start(), message);
    let module = project
        .file(file)
        .ok_or_else(|| error(format!("the project has no module '{file}'")))?;
    let host = Host::new(project).map_err(error)?;
    let options = CompileOptions {
        optimization_level,
        ..CompileOptions::new()
    };
    let source = Source::text(ModuleId::new(module.name.as_str()), module.source.as_str());
    let chunk = host
        .surface
        .compile(&source, &options)
        .map_err(|error| diagnostic_from_compile_error(file, &error))?;
    Ok(disassemble_chunk(&chunk))
}

/// Converts the failure of a preparation into diagnostics.
fn diagnostics_from_prepare_error(project: &Project, error: &PrepareGraphError) -> Vec<Diagnostic> {
    let mut diagnostics = error.diagnostics().map_or_else(Vec::new, |diagnostics| {
        diagnostics_from_graph(project, diagnostics)
    });
    if let Some(compile_error) = error.compile_error() {
        diagnostics.push(diagnostic_from_compile_error(ENTRY_MODULE, compile_error));
    }
    if diagnostics.is_empty() {
        diagnostics.push(Diagnostic::error(
            ENTRY_MODULE,
            SourceSpan::start(),
            error.to_string(),
        ));
    }
    diagnostics
}

/// Converts a compile error of the module named `file`.
fn diagnostic_from_compile_error(file: &str, error: &CompileError) -> Diagnostic {
    let span = error.location().map_or(SourceSpan::start(), |location| {
        let len = if location.end.line == location.begin.line {
            location.end.column.saturating_sub(location.begin.column)
        } else {
            0
        };
        SourceSpan::new(
            location.begin.line as usize + 1,
            location.begin.column as usize + 1,
            (len as usize).max(1),
        )
    });
    Diagnostic::error(file, span, error.message().to_owned())
        .with_category(format!("{:?}", error.kind()))
}

/// Describes the runtime error that ended a run.
fn runtime_failure(error: &ExecError) -> RuntimeFailure {
    let Some(script_error) = error.script_error() else {
        return RuntimeFailure {
            message: error.message(),
            traceback: Vec::new(),
        };
    };
    RuntimeFailure {
        message: script_error.display_message(),
        traceback: script_error.frames().iter().map(frame).collect(),
    }
}

/// Converts one traceback frame.
fn frame(frame: &TracebackFrame) -> Frame {
    Frame {
        file: module_name(&frame.chunk_name).to_owned(),
        line: frame.line.map(|line| line as usize),
        function: frame.function_name.clone(),
    }
}

/// The diagnostic that marks a runtime error in a module of `project`: at
/// the site that its message names, or else at its innermost frame. The
/// two differ when `error(message, 2)` blames the caller: the message names
/// the call, and the innermost frame the `error` call.
fn diagnostic_from_failure(project: &Project, failure: &RuntimeFailure) -> Diagnostic {
    let in_project = |(file, _): &(&str, usize)| project.file(file).is_some();
    let site = message_site(&failure.message)
        .filter(in_project)
        .or_else(|| {
            failure
                .traceback
                .iter()
                .filter_map(|frame| Some((frame.file.as_str(), frame.line?)))
                .find(in_project)
        });
    let (file, span) = site.map_or((ENTRY_MODULE, SourceSpan::start()), |(file, line)| {
        (file, SourceSpan::new(line, 1, 1))
    });
    Diagnostic::error(file, span, failure.message.clone()).with_category("runtime error")
}

/// The module and the line that start a runtime error message, such as
/// `main` and 12 for `main.luau:12: boom`.
fn message_site(message: &str) -> Option<(&str, usize)> {
    let (chunk, rest) = message.split_once(':')?;
    let (line, _) = rest.split_once(':')?;
    Some((module_name(chunk), line.parse().ok()?))
}

/// The gas profile of the last invocation of `vm`, largest line first.
fn gas_profile(vm: &Vm) -> Vec<GasLine> {
    let Some(profile) = vm.gas_profile() else {
        return Vec::new();
    };
    let mut lines = profile
        .entries()
        .iter()
        .map(|entry| GasLine {
            file: entry
                .chunk_name
                .as_deref()
                .map(|chunk| module_name(chunk).to_owned()),
            line: entry.line.map(|line| line as usize),
            function: entry.function_name.clone(),
            gas: entry.gas,
        })
        .collect::<Vec<_>>();
    lines.sort_by_key(|line| Reverse(line.gas));
    lines
}

/// A print sink that appends each printed line to `prints`.
fn print_sink(prints: Arc<Mutex<Vec<String>>>) -> PrintSink {
    Box::new(move |line| {
        let message = String::from_utf8_lossy(line)
            .trim_end_matches('\n')
            .to_owned();
        if let Ok(mut prints) = prints.lock() {
            prints.push(message);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{RunLimits, message_site, run, start};
    use crate::{canvas::DrawCommand, project::Project};

    #[test]
    fn a_runtime_error_message_names_its_site() {
        assert_eq!(message_site("main.luau:12: boom"), Some(("main", 12)));
        assert_eq!(message_site("shapes.luau:3: a: b"), Some(("shapes", 3)));
        assert_eq!(message_site("structured"), None);
        assert_eq!(message_site("note: 12: text"), None);
    }

    #[test]
    fn a_runtime_error_is_marked_at_the_line_that_raised_it() {
        let project = Project::from_files(&[
            ("main", "local lib = require(\"./lib\")\nlib.fail()\n"),
            (
                "lib",
                "local lib = {}\nfunction lib.fail()\n    error(\"boom\")\nend\nreturn lib\n",
            ),
        ]);
        let outcome = run(&project, RunLimits::default());
        let failure = outcome.failure.expect("the run fails");
        assert_eq!(failure.message, "lib.luau:3: boom");
        let diagnostic = &outcome.diagnostics[0];
        assert_eq!((diagnostic.file.as_str(), diagnostic.span.line), ("lib", 3));
        assert!(
            failure
                .traceback
                .iter()
                .any(|frame| frame.file == "main" && frame.line == Some(2)),
            "{:?}",
            failure.traceback
        );
    }

    #[test]
    fn an_error_that_blames_its_caller_is_marked_at_the_call() {
        let source = "local function check(n)\n    if n < 0 then\n        \
                      error(\"negative\", 2)\n    end\nend\ncheck(-1)\n";
        let outcome = run(&Project::single(source), RunLimits::default());
        let failure = outcome.failure.expect("the run fails");
        assert_eq!(failure.message, "main.luau:6: negative");
        assert_eq!(outcome.diagnostics[0].span.line, 6);
    }

    #[test]
    fn a_run_is_bounded_by_gas_and_by_memory() {
        let limits = RunLimits {
            gas: 100_000,
            memory_bytes: 4 << 20,
        };
        let outcome = run(&Project::single("while true do end"), limits);
        let stats = outcome.stats.expect("the run starts");
        assert_eq!(stats.gas_spent, limits.gas);
        assert!(outcome.failure.is_some());

        let grow = "local t = {}\nfor i = 1, 1e7 do t[i] = { i } end";
        let outcome = run(
            &Project::single(grow),
            RunLimits {
                gas: 1 << 40,
                ..limits
            },
        );
        let failure = outcome.failure.expect("the run fails");
        assert!(
            failure.message.contains("memory limit"),
            "{}",
            failure.message
        );
        // The VM refuses the allocation that does not fit, so the peak
        // stays within the budget.
        let stats = outcome.stats.expect("the run starts");
        assert!(stats.peak_memory_bytes <= limits.memory_bytes);
    }

    #[test]
    fn a_run_returns_values_prints_and_draws() {
        let source = "print(\"a\", 1)\ncanvas.circle(1, 2, 3)\nreturn 1, { x = \"y\" }";
        let outcome = run(&Project::single(source), RunLimits::default());
        assert!(outcome.is_ok(), "{:?}", outcome.diagnostics);
        assert_eq!(outcome.output, ["a\t1"]);
        assert_eq!(outcome.returned, ["1", "{ x = \"y\" }"]);
        assert_eq!(outcome.canvas.len(), 1);
        assert!(!outcome.gas_profile.is_empty());
    }

    /// A script that counts its frames, draws one circle for each, and
    /// fails at its fourth frame.
    const ANIMATED: &str = "--!strict\n\
        local frames = 0\n\
        canvas.animate(function(time: number, delta: number)\n\
        \tframes += 1\n\
        \tif frames == 4 then\n\
        \t\terror(\"frame four\")\n\
        \tend\n\
        \tcanvas.circle(time * 10, delta * 100, frames)\n\
        \tprint(frames)\n\
        end)\n\
        print(\"started\")\n";

    #[test]
    fn an_animation_calls_its_function_for_each_frame() {
        let (outcome, animation) = start(&Project::single(ANIMATED), RunLimits::default());
        assert!(outcome.is_ok(), "{:?}", outcome.diagnostics);
        assert_eq!(outcome.output, ["started"]);
        assert!(outcome.canvas.is_empty());
        let mut animation = animation.expect("the script started an animation");

        // The state of the script and the canvas last from frame to frame.
        let first = animation.frame(0.0, 0.5, 10_000);
        assert_eq!(first.output, ["1"]);
        assert_eq!(first.canvas.len(), 1);
        assert!(first.gas_spent > 0 && first.gas_spent < 10_000);
        assert!(!first.gas_profile.is_empty());
        let second = animation.frame(0.5, 0.5, 10_000);
        assert_eq!(second.output, ["2"]);
        assert_eq!(second.canvas.len(), 2);
        assert_eq!(second.gas_spent, first.gas_spent);

        // A frame without gas ends, and the animation goes on after it.
        let starved = animation.frame(1.0, 0.5, 3);
        assert!(starved.out_of_gas);
        assert_eq!(starved.gas_spent, 3);
        assert!(starved.failure.is_none());

        // The starved frame had counted itself, so this is the fourth.
        let failed = animation.frame(1.0, 0.5, 10_000);
        let failure = failed.failure.expect("the fourth frame fails");
        assert_eq!(failure.message, "main.luau:6: frame four");
        assert!(!failed.out_of_gas);
        let diagnostic = failed.diagnostic.expect("the failure has a diagnostic");
        assert_eq!(
            (diagnostic.file.as_str(), diagnostic.span.line),
            ("main", 6)
        );
    }

    #[test]
    fn a_run_without_an_animation_or_with_an_error_has_none() {
        let (_, animation) = start(&Project::single("print(1)"), RunLimits::default());
        assert!(animation.is_none());

        let failing = "canvas.animate(function() end)\nerror(\"boom\")";
        let (outcome, animation) = start(&Project::single(failing), RunLimits::default());
        assert!(outcome.failure.is_some());
        assert!(animation.is_none());
    }

    #[test]
    fn animate_takes_one_function() {
        let analysis = crate::analyze(&Project::single("--!strict\ncanvas.animate(1)\n"));
        assert!(!analysis.is_ok());
        // The check does not see through `any`, so the host module checks.
        let outcome = run(
            &Project::single("canvas.animate(1 :: any)"),
            RunLimits::default(),
        );
        let failure = outcome.failure.expect("the call fails");
        assert!(
            failure.message.contains("canvas.animate"),
            "{}",
            failure.message
        );
    }

    #[test]
    fn the_canvas_draws_rings_lines_through_points_and_polygons() {
        let source = "--!strict\n\
            canvas.ring(10, 20, 5, \"red\", 2)\n\
            canvas.polyline({ 0, 0, 10, 0, 10, 10 }, canvas.hsl(0, 1, 0.5, 0.5))\n\
            canvas.polygon({ 0, 0, 10, 0, 5, 8 })\n";
        let outcome = run(&Project::single(source), RunLimits::default());
        assert!(outcome.is_ok(), "{:?}", outcome.diagnostics);
        let [
            DrawCommand::Ring { radius, width, .. },
            DrawCommand::Polyline {
                points: line,
                color,
                ..
            },
            DrawCommand::Polygon {
                points: corners, ..
            },
        ] = outcome.canvas.as_slice()
        else {
            panic!("unexpected commands: {:?}", outcome.canvas);
        };
        assert_eq!((*radius, *width), (5.0, 2.0));
        assert_eq!(line.as_slice(), [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]);
        assert_eq!((color.r, color.a), (255, 128));
        assert_eq!(corners.len(), 3);

        for bad in [
            "canvas.polyline({ 0, 0, 1 })",
            "canvas.polygon({ 0, 0, 1, 1 })",
            "canvas.polyline({ 0, 0, 1, 0 / 0 })",
        ] {
            let outcome = run(&Project::single(bad), RunLimits::default());
            let failure = outcome.failure.expect("the call fails");
            assert!(failure.message.contains("'points'"), "{}", failure.message);
        }
    }

    #[test]
    fn the_canvas_bounds_the_points_of_a_run() {
        let source = "local points = {}\n\
            for i = 1, 2000 do points[i] = i end\n\
            for _ = 1, 200 do canvas.polyline(points) end\n";
        let outcome = run(&Project::single(source), RunLimits::default());
        let failure = outcome.failure.expect("the run fails");
        assert!(failure.message.contains("points"), "{}", failure.message);
        assert_eq!(outcome.canvas.len(), 100);
    }

    #[test]
    fn a_project_with_check_errors_does_not_run() {
        let outcome = run(
            &Project::single("--!strict\nprint(missing)"),
            RunLimits::default(),
        );
        assert!(!outcome.is_ok());
        assert!(outcome.stats.is_none());
        assert!(outcome.output.is_empty());
    }
}
