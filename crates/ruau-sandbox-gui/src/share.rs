//! Links that open the sandbox with a project: `#example=<slug>` for an
//! example, and `#code=<data>` for the sources of a project. The sandbox
//! opens such links; it no longer makes them.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ruau_sandbox::{Example, Project, SourceFile, example};

/// Largest number of bytes of sources that a link holds. A longer address
/// does not survive each browser and each chat program.
const MAX_SOURCE_BYTES: usize = 24 * 1024;

/// What a link opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shared {
    /// An example of the sandbox.
    Example(&'static Example),
    /// The modules of a project.
    Project(Project),
}

/// Reads the fragment of a link, with or without its leading `#`.
#[must_use]
pub fn parse(fragment: &str) -> Option<Shared> {
    let fragment = fragment.strip_prefix('#').unwrap_or(fragment);
    if let Some(slug) = fragment.strip_prefix("example=") {
        return example(slug).map(Shared::Example);
    }
    let data = fragment.strip_prefix("code=")?;
    let json = URL_SAFE_NO_PAD.decode(data).ok()?;
    let files = serde_json::from_slice::<Vec<(String, String)>>(&json).ok()?;
    let valid = !files.is_empty()
        && files.iter().all(|(name, _)| is_module_name(name))
        && files.iter().map(|(_, source)| source.len()).sum::<usize>() <= MAX_SOURCE_BYTES;
    valid.then(|| {
        Shared::Project(Project {
            files: files
                .into_iter()
                .map(|(name, source)| SourceFile::new(name, source))
                .collect(),
        })
    })
}

/// Whether `name` is a module name that the sandbox makes: letters, digits,
/// `_`, and `-`.
fn is_module_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
}

#[cfg(test)]
mod tests {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use ruau_sandbox::{EXAMPLES, Example, Project};

    use super::{MAX_SOURCE_BYTES, Shared, parse};

    /// The fragment of a link to `project`, with its leading `#`. `example` is
    /// the example that the project is, when it is unchanged.
    ///
    /// Returns `None` when the sources are too long for a link.
    fn fragment(project: &Project, example: Option<&Example>) -> Option<String> {
        if let Some(example) = example {
            return Some(format!("#example={}", example.slug));
        }
        let bytes = project
            .files
            .iter()
            .map(|file| file.source.len())
            .sum::<usize>();
        if bytes > MAX_SOURCE_BYTES {
            return None;
        }
        let files = project
            .files
            .iter()
            .map(|file| (file.name.as_str(), file.source.as_str()))
            .collect::<Vec<_>>();
        let json = serde_json::to_vec(&files).ok()?;
        Some(format!("#code={}", URL_SAFE_NO_PAD.encode(json)))
    }

    #[test]
    fn a_link_to_an_example_names_its_slug() {
        let example = &EXAMPLES[0];
        let link = fragment(&example.project(), Some(example)).expect("a link");
        assert_eq!(link, format!("#example={}", example.slug));
        assert_eq!(parse(&link), Some(Shared::Example(example)));
        assert_eq!(parse("#example=absent"), None);
    }

    #[test]
    fn a_link_to_a_project_holds_its_modules() {
        let project = Project::from_files(&[
            ("main", "print(\"é ✓\")\nreturn require(\"./lib\")\n"),
            ("lib", "return 1\n"),
        ]);
        let link = fragment(&project, None).expect("a link");
        assert!(link.starts_with("#code="));
        assert!(
            link.chars()
                .all(|character| character.is_ascii_alphanumeric() || "#=-_".contains(character)),
            "{link}"
        );
        assert_eq!(parse(&link), Some(Shared::Project(project.clone())));
        assert_eq!(parse(&link[1..]), Some(Shared::Project(project)));
    }

    #[test]
    fn a_link_refuses_long_sources_and_bad_data() {
        let long = Project::single("x".repeat(MAX_SOURCE_BYTES + 1));
        assert_eq!(fragment(&long, None), None);
        for bad in ["", "#", "#code=", "#code=!!!", "#code=e30", "#other=1"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
        // A module name must not hold a path.
        let link = fragment(&Project::from_files(&[("../etc", "return 1")]), None).expect("a link");
        assert_eq!(parse(&link), None);
    }
}
