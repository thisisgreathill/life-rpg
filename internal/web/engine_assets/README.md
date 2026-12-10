# Generated Rust engine artifacts

CI builds the pinned Rust crate and copies `life_engine.wasm` into this directory before Go tests and compilation. The binary is not committed. Without it, the preview continues to serve the legacy renderer and the engine endpoints return 404. Do not deploy the migration preview.
