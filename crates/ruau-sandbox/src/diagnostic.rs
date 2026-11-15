//! Diagnostics that the sandbox reports for a project.

/// Severity of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// The program cannot be checked or executed successfully.
    Error,
    /// The program is valid, but a likely issue was found.
    Warning,
}

/// A range in one module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceSpan {
    /// One-based line number.
    pub line: usize,
    /// One-based column number, in bytes.
    pub column: usize,
    /// Length in bytes of the range on its line.
    pub len: usize,
}

impl SourceSpan {
    /// Construct a source span.
    #[must_use]
    pub const fn new(line: usize, column: usize, len: usize) -> Self {
        Self { line, column, len }
    }

    /// The span for a diagnostic without a location: the start of the module.
    #[must_use]
    pub const fn start() -> Self {
        Self::new(1, 1, 1)
    }
}

/// A diagnostic from the check, the compiler, or a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Diagnostic severity.
    pub severity: Severity,
    /// Name of the module that the diagnostic belongs to.
    pub file: String,
    /// Primary message.
    pub message: String,
    /// Source range to mark.
    pub span: SourceSpan,
    /// Category of the diagnostic, such as `TypeMismatch`.
    pub category: Option<String>,
}

impl Diagnostic {
    /// Construct an error diagnostic.
    #[must_use]
    pub fn error(file: impl Into<String>, span: SourceSpan, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            file: file.into(),
            message: message.into(),
            span,
            category: None,
        }
    }

    /// Set the category of this diagnostic.
    #[must_use]
    pub fn with_category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }
}

/// Whether `diagnostics` holds no error.
#[must_use]
pub fn diagnostics_are_ok(diagnostics: &[Diagnostic]) -> bool {
    !diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error)
}
