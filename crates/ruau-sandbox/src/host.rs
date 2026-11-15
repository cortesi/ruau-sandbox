//! The Ruau surface that the sandbox checks and runs a project on.

use std::sync::Arc;

use ruau::{
    module::json,
    source::{InMemorySource, ModuleId, SourceMetadata},
    surface::Surface,
};

use crate::{
    canvas::{self, CanvasLog, FrameSlot},
    project::Project,
};

/// A surface for one project, with the handles that a caller reads after a
/// check or a run.
pub struct Host {
    /// Surface with the host modules and the modules of the project.
    pub surface: Surface,
    /// The modules of the project, as the source of each `require`.
    pub modules: Arc<InMemorySource>,
    /// The drawing commands of the `canvas` host module.
    pub canvas: CanvasLog,
    /// The function that the script gave to `canvas.animate`.
    pub frame: FrameSlot,
}

impl Host {
    /// Builds the surface for `project`: the standard libraries, the `json`
    /// and `canvas` host modules, and the modules of the project.
    pub fn new(project: &Project) -> Result<Self, String> {
        let mut modules = InMemorySource::new();
        for file in &project.files {
            modules.insert_with_metadata(
                ModuleId::new(file.name.as_str()),
                file.source.as_bytes(),
                SourceMetadata::new(file.display_name()),
            );
        }
        let modules = Arc::new(modules);
        let canvas = CanvasLog::default();
        let frame = FrameSlot::default();
        let surface = Surface::builder()
            .module(json::native_module())
            .module(canvas::native_module(&canvas, &frame))
            .module_source(modules.clone())
            .build()
            .map_err(|error| format!("failed to build the Ruau surface: {error}"))?;
        Ok(Self {
            surface,
            modules,
            canvas,
            frame,
        })
    }
}

/// The declarations of the host modules, as pairs of a module name and its
/// declaration source.
#[must_use]
pub fn host_declarations() -> Vec<(&'static str, &'static str)> {
    vec![
        (canvas::CANVAS_MODULE, canvas::CANVAS_DECLARATION),
        (json::MODULE_NAME, json::PUBLIC_DECLARATION),
    ]
}
