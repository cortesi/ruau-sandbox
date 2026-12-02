//! Type analysis of a project: its diagnostics, and the types that the
//! checker inferred.

use ruau::{
    source::ModuleName,
    syntax::Position,
    typecheck::{
        CheckedGraph, CheckedModule, GraphDiagnostics, ModuleDiagnosticRecord,
        OneBasedDiagnosticLocation, Severity as RuauSeverity,
        queries::{find_binding_at_position, type_at_position},
        types::Arena,
    },
};

use crate::{
    diagnostic::{Diagnostic, Severity, SourceSpan, diagnostics_are_ok},
    host::Host,
    project::{ENTRY_MODULE, Project, module_name},
};

/// How the checker renders the type of an expression that failed the check.
const ERROR_TYPE: &str = "*error-type*";

/// Result of the type analysis of a project.
#[derive(Debug, Default)]
pub struct Analysis {
    /// Diagnostics of each module of the project.
    pub diagnostics: Vec<Diagnostic>,
    /// The checked modules, when the check ran.
    types: Option<TypeIndex>,
}

/// The checked modules of a project, with the arena that holds their types.
#[derive(Debug)]
struct TypeIndex {
    /// One graph for the entry module, and one for each module that the
    /// graphs before it do not reach.
    graphs: Vec<CheckedGraph>,
    /// The arena of the checker that made the graphs.
    arena: Arena,
}

impl TypeIndex {
    /// The checked module named `file`.
    fn module(&self, file: &str) -> Option<&CheckedModule> {
        let name = ModuleName::from(file);
        self.graphs
            .iter()
            .find_map(|graph| graph.checked_module(&name))
    }
}

impl Analysis {
    /// Whether the analysis found no error.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        diagnostics_are_ok(&self.diagnostics)
    }

    /// The diagnostics of the module named `file`.
    pub fn file_diagnostics<'a>(&'a self, file: &'a str) -> impl Iterator<Item = &'a Diagnostic> {
        self.diagnostics
            .iter()
            .filter(move |diagnostic| diagnostic.file == file)
    }

    /// Describes the binding or the expression at a one-based `line` and
    /// byte `column` of the module named `file`: `name: type` for a binding,
    /// and the type alone for another expression.
    #[must_use]
    pub fn hover(&self, file: &str, line: usize, column: usize) -> Option<String> {
        let types = self.types.as_ref()?;
        let module = types.module(file)?;
        let position = Position {
            line: u32::try_from(line.checked_sub(1)?).ok()?,
            column: u32::try_from(column.checked_sub(1)?).ok()?,
        };
        // An expression that failed the check has the error type, which
        // says nothing more than the diagnostic at the same place.
        let summary = |ty| Some(types.arena.summary(ty)).filter(|text| text != ERROR_TYPE);
        let here = || {
            // The query allocates the type that it presents, so it runs in a
            // copy of the arena.
            let mut arena = types.arena.clone();
            let ty = type_at_position(module, &mut arena, position)?;
            Some(arena.summary(ty)).filter(|text| text != ERROR_TYPE)
        };
        let Some(binding) = find_binding_at_position(module, position) else {
            return here();
        };
        // At a use of a name, the type of the expression is the type that
        // the name has there, after each refinement. At its declaration
        // there is no such expression, and the binding has the type.
        let declared_here = binding
            .declaration_location
            .is_some_and(|location| (location.begin..location.end).contains(&position));
        let declared = || binding.ty.and_then(summary);
        let text = if declared_here {
            declared()
        } else {
            here().or_else(declared)
        };
        text.map(|text| format!("{}: {text}", binding.name))
    }
}

/// Checks each module of `project`.
#[must_use]
pub fn analyze(project: &Project) -> Analysis {
    let host = match Host::new(project) {
        Ok(host) => host,
        Err(message) => {
            return Analysis {
                diagnostics: vec![Diagnostic::error(
                    ENTRY_MODULE,
                    SourceSpan::start(),
                    message,
                )],
                types: None,
            };
        }
    };
    let mut checker = host.surface.new_graph_checker(host.modules.as_ref());
    let mut diagnostics = Vec::new();
    let mut graphs: Vec<CheckedGraph> = Vec::new();
    for file in &project.files {
        let name = ModuleName::from(file.name.as_str());
        if graphs
            .iter()
            .any(|graph| graph.checked_module(&name).is_some())
        {
            continue;
        }
        match checker.check_graph_blocking(name) {
            Ok(graph) => {
                for diagnostic in diagnostics_from_graph(project, graph.diagnostics()) {
                    if !diagnostics.contains(&diagnostic) {
                        diagnostics.push(diagnostic);
                    }
                }
                graphs.push(graph);
            }
            Err(error) => diagnostics.push(Diagnostic::error(
                &file.name,
                SourceSpan::start(),
                error.to_string(),
            )),
        }
    }
    sort_diagnostics(project, &mut diagnostics);
    let arena = checker.checker().arena().clone();
    Analysis {
        diagnostics,
        types: Some(TypeIndex { graphs, arena }),
    }
}

/// Converts the diagnostics of a checked graph of `project`, in source
/// order.
pub fn diagnostics_from_graph(
    project: &Project,
    diagnostics: &GraphDiagnostics,
) -> Vec<Diagnostic> {
    let mut diagnostics = diagnostics
        .records()
        .map(|record| diagnostic_from_record(project, record))
        .collect::<Vec<_>>();
    sort_diagnostics(project, &mut diagnostics);
    diagnostics
}

/// Sorts `diagnostics` by the order of their modules in `project`, then by
/// their position.
fn sort_diagnostics(project: &Project, diagnostics: &mut [Diagnostic]) {
    diagnostics.sort_by_key(|diagnostic| {
        let module = project
            .files
            .iter()
            .position(|file| file.name == diagnostic.file);
        (module, diagnostic.span.line, diagnostic.span.column)
    });
}

/// Converts one diagnostic of a module of `project`.
fn diagnostic_from_record(project: &Project, record: ModuleDiagnosticRecord) -> Diagnostic {
    // A diagnostic of a module outside the project, such as a module that
    // does not resolve, belongs to the entry module.
    let module = record.module.to_string();
    let display = module_name(&record.display_name);
    let file = if project.file(&module).is_some() {
        module
    } else if project.file(display).is_some() {
        display.to_owned()
    } else {
        ENTRY_MODULE.to_owned()
    };
    let diagnostic = record.diagnostic;
    Diagnostic {
        severity: match diagnostic.severity {
            RuauSeverity::Error => Severity::Error,
            RuauSeverity::Warning | RuauSeverity::Info => Severity::Warning,
        },
        file,
        message: diagnostic.message,
        span: span_from_location(diagnostic.primary_location),
        category: Some(diagnostic.category_label),
    }
}

/// Converts a diagnostic location. A range of several lines marks its start.
fn span_from_location(location: OneBasedDiagnosticLocation) -> SourceSpan {
    if location.is_missing() {
        return SourceSpan::start();
    }
    let len = if location.end.line == location.begin.line {
        location.end.column.saturating_sub(location.begin.column)
    } else {
        0
    };
    SourceSpan::new(
        location.begin.line as usize,
        location.begin.column as usize,
        (len as usize).max(1),
    )
}

#[cfg(test)]
mod tests {
    use super::analyze;
    use crate::project::Project;

    #[test]
    fn hover_names_a_binding_and_its_type() {
        let project = Project::from_files(&[
            (
                "main",
                "--!strict\nlocal lib = require(\"./lib\")\nlocal total = lib.double(21)\nprint(orgin)\n",
            ),
            (
                "lib",
                "--!strict\nlocal lib = {}\nfunction lib.double(n: number): number\n    return n * 2\nend\nreturn lib\n",
            ),
        ]);
        let analysis = analyze(&project);
        assert_eq!(
            analysis.hover("main", 3, 7).as_deref(),
            Some("total: number")
        );
        assert_eq!(
            analysis.hover("main", 3, 19).as_deref(),
            Some("(number) -> number")
        );
        assert_eq!(analysis.hover("lib", 3, 21).as_deref(), Some("n: number"));
        // The unknown name has a diagnostic, and no type worth showing.
        assert_eq!(analysis.hover("main", 4, 8), None);
        assert_eq!(analysis.hover("main", 99, 1), None);
        assert_eq!(analysis.hover("absent", 1, 1), None);
    }

    #[test]
    fn hover_shows_the_refined_type_of_a_name() {
        let source = "--!strict\n\
            type Shape = { kind: \"circle\", radius: number } | { kind: \"rect\", side: number }\n\
            local function area(shape: Shape, limit: number?): number\n\
            \tif limit then\n\
            \t\tprint(limit)\n\
            \tend\n\
            \tif shape.kind == \"circle\" then\n\
            \t\treturn shape.radius\n\
            \tend\n\
            \treturn shape.side\n\
            end\n";
        let analysis = analyze(&Project::single(source));
        assert!(analysis.is_ok(), "{:?}", analysis.diagnostics);
        // The parameter is optional where it is declared, and a number
        // inside the branch that tests it.
        assert_eq!(
            analysis.hover("main", 3, 35).as_deref(),
            Some("limit: nil | number")
        );
        assert_eq!(
            analysis.hover("main", 5, 9).as_deref(),
            Some("limit: number")
        );
        let narrowed = analysis.hover("main", 8, 10).expect("a hover");
        assert!(narrowed.contains("radius"), "{narrowed}");
        assert!(!narrowed.contains("side"), "{narrowed}");
    }

    #[test]
    fn diagnostics_are_in_source_order_and_name_their_module() {
        let project = Project::from_files(&[
            (
                "main",
                "--!strict\nlocal lib = require(\"./lib\")\nprint(b)\nprint(a)\n",
            ),
            ("lib", "--!strict\nlocal n: number = \"text\"\nreturn {}\n"),
        ]);
        let analysis = analyze(&project);
        let sites = analysis
            .diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.file.as_str(), diagnostic.span.line))
            .collect::<Vec<_>>();
        assert_eq!(sites, [("main", 3), ("main", 4), ("lib", 2)]);
        assert_eq!(analysis.file_diagnostics("lib").count(), 1);
    }

    #[test]
    fn a_module_that_no_other_module_requires_is_checked() {
        let project = Project::from_files(&[
            ("main", "--!strict\nreturn 1\n"),
            ("spare", "--!strict\nlocal n: number = \"text\"\n"),
        ]);
        let analysis = analyze(&project);
        assert_eq!(analysis.diagnostics.len(), 1);
        assert_eq!(analysis.diagnostics[0].file, "spare");
        assert_eq!(analysis.hover("spare", 2, 7).as_deref(), Some("n: number"));
    }

    #[test]
    fn a_missing_module_and_a_syntax_error_are_diagnostics_of_the_entry_module() {
        let missing = analyze(&Project::single("return require(\"./missing\")"));
        assert!(!missing.is_ok());
        assert_eq!(missing.diagnostics[0].file, "main");

        let syntax = analyze(&Project::single("local function broken("));
        assert!(!syntax.is_ok());
        assert_eq!(syntax.diagnostics[0].span.line, 1);
    }
}
