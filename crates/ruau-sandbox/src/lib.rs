//! Checker, compiler, and executor behind the Ruau sandbox UI.
//!
//! This crate is a thin adapter over Ruau. A [`Project`] is a set of Luau
//! modules. [`analyze`] checks them and answers type queries, [`run`]
//! executes the entry module on a metered VM, and [`disassemble`] lists the
//! bytecode of one module. The `canvas` host module shows how a host gives a
//! script a typed API.

mod analysis;
mod canvas;
mod diagnostic;
mod examples;
mod host;
mod project;
mod run;
mod value;

pub use analysis::{Analysis, analyze};
pub use canvas::{CANVAS_HEIGHT, CANVAS_WIDTH, Color, DrawCommand};
pub use diagnostic::{Diagnostic, Severity, SourceSpan};
pub use examples::{EXAMPLES, Example, Expectation, example};
pub use host::host_declarations;
pub use project::{Project, SourceFile, display_name};
pub use run::{
    Animation, Frame, FrameOutcome, GasLine, RunLimits, RunOutcome, RunStats, RuntimeFailure,
    disassemble, run, start,
};
