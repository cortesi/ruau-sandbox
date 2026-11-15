//! The state of the sandbox: the project, its analysis, and the last run.

use std::{collections::HashMap, time::Duration};

use eguidev::ScrollAreaState;
use ruau_sandbox::{
    Analysis, Diagnostic, EXAMPLES, Example, Project, RunLimits, RunOutcome, SourceFile, analyze,
    disassemble, run,
};
use web_time::Instant;

use crate::{
    layout::DEFAULT_SPLIT_RATIO,
    share::{self, Shared},
};

/// A tab of the results pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// What the last run printed, drew, and returned.
    Output,
    /// The diagnostics of the project.
    Problems,
    /// The bytecode of the active module.
    Bytecode,
    /// The gas that the last run spent, by source line.
    Gas,
    /// The declarations of the host modules.
    Api,
}

impl Tab {
    /// The tabs, in display order.
    pub const ALL: [Self; 5] = [
        Self::Output,
        Self::Problems,
        Self::Bytecode,
        Self::Gas,
        Self::Api,
    ];

    /// Name shown on the tab.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Output => "Output",
            Self::Problems => "Problems",
            Self::Bytecode => "Bytecode",
            Self::Gas => "Gas",
            Self::Api => "Host API",
        }
    }

    /// Identifier of the tab for automation.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Output => "tab.output",
            Self::Problems => "tab.problems",
            Self::Bytecode => "tab.bytecode",
            Self::Gas => "tab.gas",
            Self::Api => "tab.api",
        }
    }
}

/// One run of the project.
#[derive(Debug, Clone)]
pub struct RunRecord {
    /// One-based number of the run since the project was loaded.
    pub number: usize,
    /// What the run did.
    pub outcome: RunOutcome,
    /// Wall-clock time of the check, the compilation, and the execution.
    pub elapsed: Duration,
}

impl RunRecord {
    /// The printed lines, the returned values, and the error of the run, as
    /// one text.
    #[must_use]
    pub fn text(&self) -> String {
        let mut lines = self.outcome.output.clone();
        if !self.outcome.returned.is_empty() {
            lines.push(format!("return {}", self.outcome.returned.join(", ")));
        }
        if self.outcome.stats.is_none() {
            lines.push("The run did not start: fix the problems first.".to_owned());
        }
        if let Some(failure) = &self.outcome.failure {
            lines.push(format!("error: {}", failure.message));
        }
        lines.join("\n")
    }
}

/// The gas of the last run, for the marks in the gutter of the editor.
#[derive(Debug, Clone, Default)]
pub struct GasMarks {
    /// Gas by one-based line of the module that the editor shows.
    pub lines: HashMap<usize, u64>,
    /// Gas of the most expensive line of the run, in any module.
    pub peak: u64,
    /// Gas of the whole run.
    pub total: u64,
}

/// A request to show a line of a module in the editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jump {
    /// Name of the module.
    pub file: String,
    /// One-based line number.
    pub line: usize,
}

/// The bytecode listing of one module at one optimization level.
#[derive(Debug, Clone)]
struct Listing {
    /// Name of the module.
    file: String,
    /// Optimization level of the compilation.
    level: u8,
    /// Revision of the project that the listing belongs to.
    revision: u64,
    /// The listing, or the error of the compilation.
    result: Result<String, Diagnostic>,
}

/// Mutable app state shared with eguidev fixtures.
#[derive(Debug)]
pub struct AppState {
    /// The modules in the editor.
    pub project: Project,
    /// Index of the module that the editor shows.
    pub active: usize,
    /// The analysis of the project as it is now.
    pub analysis: Analysis,
    /// Wall-clock time of the last analysis.
    pub check_time: Duration,
    /// The last run.
    pub last_run: Option<RunRecord>,
    /// Number of runs since the project was loaded.
    pub run_count: usize,
    /// The tab that the results pane shows.
    pub tab: Tab,
    /// Optimization level of the bytecode listing.
    pub optimization_level: u8,
    /// The budget of a run.
    pub limits: RunLimits,
    /// The example that the project came from.
    pub example: Option<&'static Example>,
    /// Whether the project differs from the example that it came from.
    pub modified: bool,
    /// A line that the editor must show in its next frame.
    pub jump: Option<Jump>,
    /// One-based line and column of the text cursor in the active module.
    pub cursor: Option<(usize, usize)>,
    /// Index of the host module that the Host API tab shows.
    pub api_module: usize,
    /// The part of the width of the workspace that the editor pane takes.
    pub split_ratio: f32,
    /// What the last use of the share button did, and when.
    pub share_notice: Option<(Instant, &'static str)>,
    /// Scroll position of the editor.
    pub editor_scroll: ScrollAreaState,
    /// Scroll position of the console.
    pub output_scroll: ScrollAreaState,
    /// Scroll position of the examples menu.
    pub examples_scroll: ScrollAreaState,
    /// Counter that each change of the project increments.
    revision: u64,
    /// The revision of the project that the last run executed.
    run_revision: Option<u64>,
    /// The last bytecode listing.
    listing: Option<Listing>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::from_example(&EXAMPLES[0])
    }
}

impl AppState {
    /// A state that holds `project`, checked and not yet run.
    fn new(project: Project, example: Option<&'static Example>) -> Self {
        let mut state = Self {
            project,
            active: 0,
            analysis: Analysis::default(),
            check_time: Duration::ZERO,
            last_run: None,
            run_count: 0,
            tab: Tab::Output,
            optimization_level: 1,
            limits: RunLimits::default(),
            example,
            modified: false,
            jump: None,
            cursor: None,
            api_module: 0,
            split_ratio: DEFAULT_SPLIT_RATIO,
            share_notice: None,
            editor_scroll: ScrollAreaState::default(),
            output_scroll: ScrollAreaState::default(),
            examples_scroll: ScrollAreaState::default(),
            revision: 0,
            run_revision: None,
            listing: None,
        };
        state.refresh_check();
        state
    }

    /// A state that holds one module with `source`.
    #[must_use]
    pub fn with_source(source: String) -> Self {
        Self::new(Project::single(source), None)
    }

    /// A state that holds what the fragment of a link names, after its first
    /// run, or the first example when the fragment names nothing.
    #[must_use]
    pub fn from_link(fragment: &str) -> Self {
        match share::parse(fragment) {
            Some(Shared::Example(example)) => Self::from_example(example),
            Some(Shared::Project(project)) => {
                let mut state = Self::new(project, None);
                state.run();
                state
            }
            None => Self::default(),
        }
    }

    /// The address of a link that opens this project in the sandbox at
    /// `base`, or `None` when the sources are too long for a link.
    #[must_use]
    pub fn link(&self, base: &str) -> Option<String> {
        let example = self.example.filter(|_| !self.modified);
        let fragment = share::fragment(&self.project, example)?;
        Some(format!("{base}{fragment}"))
    }

    /// A state that holds `example`, after its first run.
    #[must_use]
    pub fn from_example(example: &'static Example) -> Self {
        let mut state = Self::new(example.project(), Some(example));
        state.run();
        state
    }

    /// Replaces the project with `example`, and runs it. The split of the
    /// workspace and the budget of a run stay as the user set them.
    pub fn load_example(&mut self, example: &'static Example) {
        let (limits, split_ratio) = (self.limits, self.split_ratio);
        *self = Self::from_example(example);
        self.split_ratio = split_ratio;
        if limits != self.limits {
            self.limits = limits;
            self.run();
        }
    }

    /// The module that the editor shows.
    #[must_use]
    pub fn active_file(&self) -> &SourceFile {
        &self.project.files[self.active]
    }

    /// Records a change of a source, and checks the project again.
    pub fn source_changed(&mut self) {
        self.modified = true;
        self.revision += 1;
        self.refresh_check();
    }

    /// Checks the project again.
    fn refresh_check(&mut self) {
        let start = Instant::now();
        self.analysis = analyze(&self.project);
        self.check_time = start.elapsed();
    }

    /// Runs the project, and shows the tab that holds what the run gave.
    pub fn run(&mut self) {
        let start = Instant::now();
        let outcome = run(&self.project, self.limits);
        let elapsed = start.elapsed();
        self.run_count += 1;
        self.run_revision = Some(self.revision);
        self.tab = if outcome.stats.is_none() {
            Tab::Problems
        } else {
            Tab::Output
        };
        self.last_run = Some(RunRecord {
            number: self.run_count,
            outcome,
            elapsed,
        });
        self.output_scroll.reset();
    }

    /// Shows the module at `index` in the editor.
    pub fn set_active(&mut self, index: usize) {
        if index < self.project.files.len() && index != self.active {
            self.active = index;
            self.cursor = None;
            self.editor_scroll.reset();
        }
    }

    /// Adds an empty module with a name that the project does not hold, and
    /// shows it.
    pub fn add_file(&mut self) {
        let name = (1..)
            .map(|number| format!("module{number}"))
            .find(|name| self.project.file(name).is_none())
            .unwrap_or_else(|| "module".to_owned());
        let source = format!(
            "--!strict\n-- Require this module from another one:\n\
             -- local {name} = require(\"./{name}\")\n\nlocal {name} = {{}}\n\nreturn {name}\n"
        );
        self.project.files.push(SourceFile::new(name, source));
        self.set_active(self.project.files.len() - 1);
        self.source_changed();
    }

    /// Removes the module at `index`. The entry module stays.
    pub fn remove_file(&mut self, index: usize) {
        if index == 0 || index >= self.project.files.len() {
            return;
        }
        self.project.files.remove(index);
        if self.active >= index {
            self.active -= 1;
            self.cursor = None;
            self.editor_scroll.reset();
        }
        self.source_changed();
    }

    /// Shows `line` of the module named `file` in the editor.
    pub fn jump_to(&mut self, file: &str, line: usize) {
        if let Some(index) = self.project.files.iter().position(|f| f.name == file) {
            self.set_active(index);
            self.jump = Some(Jump {
                file: file.to_owned(),
                line,
            });
        }
    }

    /// The bytecode listing of the active module at the selected
    /// optimization level, or the error of its compilation.
    pub fn listing(&mut self) -> &Result<String, Diagnostic> {
        let file = self.active_file().name.clone();
        let fresh = self.listing.as_ref().is_some_and(|listing| {
            listing.file == file
                && listing.level == self.optimization_level
                && listing.revision == self.revision
        });
        if !fresh {
            self.listing = None;
        }
        let (level, revision) = (self.optimization_level, self.revision);
        let project = &self.project;
        &self
            .listing
            .get_or_insert_with(|| Listing {
                result: disassemble(project, &file, level),
                file,
                level,
                revision,
            })
            .result
    }

    /// The gas that the last run spent on each line of the module named
    /// `file`. The marks are empty after an edit: a run belongs to the
    /// sources that it ran, and its lines no longer match the editor.
    #[must_use]
    pub fn gas_marks(&self, file: &str) -> GasMarks {
        let mut marks = GasMarks::default();
        if self.modified_since_run() {
            return marks;
        }
        let Some(record) = &self.last_run else {
            return marks;
        };
        for entry in &record.outcome.gas_profile {
            marks.peak = marks.peak.max(entry.gas);
            marks.total += entry.gas;
            if let Some(line) = entry.line
                && entry.file.as_deref() == Some(file)
            {
                *marks.lines.entry(line).or_insert(0) += entry.gas;
            }
        }
        marks
    }

    /// Whether a source changed after the last run.
    #[must_use]
    pub fn modified_since_run(&self) -> bool {
        self.run_revision != Some(self.revision)
    }
}
