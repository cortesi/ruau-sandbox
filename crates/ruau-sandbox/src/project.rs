//! The sources that the sandbox checks and runs.

/// Name of the module that a run starts from.
pub const ENTRY_MODULE: &str = "main";

/// One Luau module of a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Module name, without an extension. Another module requires it as
    /// `require("./name")`.
    pub name: String,
    /// Luau source text.
    pub source: String,
}

impl SourceFile {
    /// Construct a module from its name and source.
    #[must_use]
    pub fn new(name: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            source: source.into(),
        }
    }

    /// File name shown to the user, such as `main.luau`.
    #[must_use]
    pub fn display_name(&self) -> String {
        display_name(&self.name)
    }
}

/// File name shown for the module `name`.
#[must_use]
pub fn display_name(name: &str) -> String {
    format!("{name}.luau")
}

/// Module name of a displayed file or chunk name, such as `main` for
/// `main.luau`.
#[must_use]
pub fn module_name(display_name: &str) -> &str {
    display_name.strip_suffix(".luau").unwrap_or(display_name)
}

/// A set of Luau modules. The first module is the entry module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// Modules of the project, entry module first.
    pub files: Vec<SourceFile>,
}

impl Project {
    /// Construct a project of one entry module.
    #[must_use]
    pub fn single(source: impl Into<String>) -> Self {
        Self {
            files: vec![SourceFile::new(ENTRY_MODULE, source)],
        }
    }

    /// Construct a project from pairs of a module name and its source. The
    /// first pair is the entry module.
    #[must_use]
    pub fn from_files(files: &[(&str, &str)]) -> Self {
        Self {
            files: files
                .iter()
                .map(|(name, source)| SourceFile::new(*name, *source))
                .collect(),
        }
    }

    /// The module that a run starts from.
    #[must_use]
    pub fn entry(&self) -> Option<&SourceFile> {
        self.files.first()
    }

    /// The module named `name`.
    #[must_use]
    pub fn file(&self, name: &str) -> Option<&SourceFile> {
        self.files.iter().find(|file| file.name == name)
    }
}
