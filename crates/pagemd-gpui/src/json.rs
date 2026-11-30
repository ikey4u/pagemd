//! Native JSON tree viewer for large documents.
mod native {
    include!("../../pagemd-json/src/render_native.rs");
}
pub use native::{JsonHeader, JsonView};
pub use pagemd_json as model;
