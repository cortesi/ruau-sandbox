//! The example programs of the sandbox.

use crate::project::Project;

/// What the sandbox does with an example.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expectation {
    /// The example checks without an error and runs to its end.
    Runs,
    /// The check reports errors, which the example shows on purpose.
    CheckErrors,
    /// The example checks, and a runtime error ends its run on purpose.
    RuntimeError,
}

/// One example program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Example {
    /// Stable identifier, used in links and in tests.
    pub slug: &'static str,
    /// Name shown in the examples menu.
    pub title: &'static str,
    /// Heading that the menu lists the example under.
    pub group: &'static str,
    /// One sentence on what the example shows.
    pub summary: &'static str,
    /// Modules of the example, as pairs of a module name and its source. The
    /// first module is the entry module.
    pub files: &'static [(&'static str, &'static str)],
    /// What the sandbox does with the example.
    pub expect: Expectation,
    /// The gas budget that the example runs with, when it is not the budget
    /// that the user selected. An example sets it to show a run that spends
    /// its budget.
    pub gas: Option<u64>,
}

impl Example {
    /// The project that holds the modules of this example.
    #[must_use]
    pub fn project(&self) -> Project {
        Project::from_files(self.files)
    }
}

/// The example programs, in menu order. The first example is the program
/// that the sandbox opens with.
pub const EXAMPLES: &[Example] = &[
    Example {
        slug: "welcome",
        title: "Welcome",
        group: "Showcase",
        summary: "A typed function, and a host module that draws and animates.",
        files: &[("main", include_str!("../programs/welcome/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "fireworks",
        title: "Fireworks",
        group: "Showcase",
        summary: "Shells that burst into sparks, with gravity and fading color.",
        files: &[("main", include_str!("../programs/fireworks/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "torus",
        title: "Torus",
        group: "Showcase",
        summary: "A solid torus that turns in 3D, with shaded faces and a highlight.",
        files: &[("main", include_str!("../programs/torus/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "spirograph",
        title: "Spirograph",
        group: "Showcase",
        summary: "A wheel that rolls inside a ring and draws a curve with its pen.",
        files: &[("main", include_str!("../programs/spirograph/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "mandelbrot",
        title: "Mandelbrot",
        group: "Showcase",
        summary: "The Mandelbrot set, drawn one row of cells per frame.",
        files: &[("main", include_str!("../programs/mandelbrot/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "inference",
        title: "Inference",
        group: "Type checker",
        summary: "Types that the checker infers for functions, tables, and closures.",
        files: &[("main", include_str!("../programs/inference/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "tagged-unions",
        title: "Tagged unions",
        group: "Type checker",
        summary: "A union of records that a test of its `kind` field narrows.",
        files: &[("main", include_str!("../programs/tagged-unions/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "generics",
        title: "Generics",
        group: "Type checker",
        summary: "Generic functions and a generic type alias that keep precise types.",
        files: &[("main", include_str!("../programs/generics/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "type-errors",
        title: "Type errors",
        group: "Type checker",
        summary: "Six common mistakes that the checker reports before a run.",
        files: &[("main", include_str!("../programs/type-errors/main.luau"))],
        expect: Expectation::CheckErrors,
        gas: None,
    },
    Example {
        slug: "table-iteration",
        title: "Table iteration",
        group: "Type checker",
        summary: "A typed loop over a record table, which Ruau accepts on purpose.",
        files: &[(
            "main",
            include_str!("../programs/table-iteration/main.luau"),
        )],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "objects",
        title: "Objects",
        group: "Language",
        summary: "A class built from a metatable, with methods that type `self`.",
        files: &[("main", include_str!("../programs/objects/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "coroutines",
        title: "Coroutines",
        group: "Language",
        summary: "A lazy generator that walks a tree with coroutines.",
        files: &[("main", include_str!("../programs/coroutines/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "strings",
        title: "Strings",
        group: "Language",
        summary: "String formatting, patterns, and interpolation.",
        files: &[("main", include_str!("../programs/strings/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "fractal-tree",
        title: "Fractal tree",
        group: "Embedding",
        summary: "A recursive tree drawn on the canvas, colored by depth.",
        files: &[("main", include_str!("../programs/fractal-tree/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "plot",
        title: "Plot",
        group: "Embedding",
        summary: "Three functions plotted with a grid, axes, and a legend.",
        files: &[("main", include_str!("../programs/plot/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "modules",
        title: "Modules",
        group: "Embedding",
        summary: "Three modules that share functions and exported types.",
        files: &[
            ("main", include_str!("../programs/modules/main.luau")),
            (
                "geometry",
                include_str!("../programs/modules/geometry.luau"),
            ),
            ("palette", include_str!("../programs/modules/palette.luau")),
        ],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "json",
        title: "JSON",
        group: "Embedding",
        summary: "The `json` host module: serialize, deserialize, and typed getters.",
        files: &[("main", include_str!("../programs/json/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "runaway-loop",
        title: "Runaway loop",
        group: "Metered VM",
        summary: "An endless loop that the gas budget stops.",
        files: &[("main", include_str!("../programs/runaway-loop/main.luau"))],
        expect: Expectation::RuntimeError,
        gas: None,
    },
    Example {
        slug: "memory-limit",
        title: "Memory limit",
        group: "Metered VM",
        summary: "A cache that grows until the memory budget stops it.",
        files: &[("main", include_str!("../programs/memory-limit/main.luau"))],
        expect: Expectation::RuntimeError,
        gas: None,
    },
    Example {
        slug: "gas-budget",
        title: "Gas budget",
        group: "Metered VM",
        summary: "An animation that spends a small gas budget, and plays on with more.",
        files: &[("main", include_str!("../programs/gas-budget/main.luau"))],
        expect: Expectation::Runs,
        gas: Some(600_000),
    },
    Example {
        slug: "gas-profile",
        title: "Gas profile",
        group: "Metered VM",
        summary: "Naive and memoized Fibonacci, and the gas that each line spends.",
        files: &[("main", include_str!("../programs/gas-profile/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
    Example {
        slug: "determinism",
        title: "Determinism",
        group: "Metered VM",
        summary: "A fixed clock and random seed, so each run prints the same output.",
        files: &[("main", include_str!("../programs/determinism/main.luau"))],
        expect: Expectation::Runs,
        gas: None,
    },
];

/// The example with the identifier `slug`.
#[must_use]
pub fn example(slug: &str) -> Option<&'static Example> {
    EXAMPLES.iter().find(|example| example.slug == slug)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{EXAMPLES, Expectation};
    use crate::{RunLimits, analyze, run};

    #[test]
    fn examples_do_what_they_state() {
        for example in EXAMPLES {
            let project = example.project();
            let analysis = analyze(&project);
            let outcome = run(&project, RunLimits::default());
            match example.expect {
                Expectation::Runs => {
                    assert!(
                        analysis.diagnostics.is_empty(),
                        "`{}` has diagnostics: {:#?}",
                        example.slug,
                        analysis.diagnostics
                    );
                    assert!(
                        outcome.is_ok(),
                        "`{}` fails: {:#?}",
                        example.slug,
                        outcome.diagnostics
                    );
                }
                Expectation::CheckErrors => {
                    assert!(
                        !analysis.is_ok(),
                        "`{}` checks without an error",
                        example.slug
                    );
                    assert!(outcome.stats.is_none(), "`{}` ran", example.slug);
                }
                Expectation::RuntimeError => {
                    assert!(
                        analysis.is_ok(),
                        "`{}` has check errors: {:#?}",
                        example.slug,
                        analysis.diagnostics
                    );
                    assert!(
                        outcome.failure.is_some(),
                        "`{}` ends without a runtime error",
                        example.slug
                    );
                }
            }
        }
    }

    #[test]
    fn examples_have_unique_slugs_and_an_entry_module() {
        let mut slugs = BTreeSet::new();
        for example in EXAMPLES {
            assert!(slugs.insert(example.slug), "`{}` repeats", example.slug);
            assert_eq!(
                example.files.first().map(|(name, _)| *name),
                Some("main"),
                "`{}` does not start with the entry module",
                example.slug
            );
            assert_eq!(super::example(example.slug), Some(example));
        }
    }

    #[test]
    fn the_first_example_draws_and_prints() {
        let outcome = run(&EXAMPLES[0].project(), RunLimits::default());
        assert!(outcome.is_ok(), "{:#?}", outcome.diagnostics);
        assert!(!outcome.canvas.is_empty());
        assert!(!outcome.output.is_empty());
    }

    /// The hover at the first `needle` in the entry module of the example
    /// `slug`. The needle starts with the name to hover.
    fn hover_at(slug: &str, needle: &str) -> Option<String> {
        let example = super::example(slug).expect("the example exists");
        let source = example.files[0].1;
        let offset = source.find(needle).expect("the source holds the needle");
        let before = &source[..offset];
        let line = before.matches('\n').count() + 1;
        let column = offset - before.rfind('\n').map_or(0, |newline| newline + 1) + 1;
        analyze(&example.project()).hover("main", line, column)
    }

    #[test]
    fn the_inference_example_shows_the_hovers_that_its_comments_name() {
        let room = "{ depth: number, name: string, width: number }";
        let cases = [
            ("area(width", "area: (number, number) -> number".to_owned()),
            (
                "convert(value",
                "convert: <a, b>(a, b) -> mul<a, b>".to_owned(),
            ),
            ("a, b)\n    return", format!("a: {room}")),
            ("b)\n    return", format!("b: {room}")),
            ("largest =", format!("largest: {room}")),
            ("counter()\n", "counter: () -> () -> number".to_owned()),
            ("feet =", "feet: number".to_owned()),
        ];
        for (needle, expected) in cases {
            let hover = hover_at("inference", needle);
            assert_eq!(hover.as_deref(), Some(expected.as_str()), "{needle:?}");
        }
    }
}
