# Life RPG — Mandatory engineering rules

These repository-wide rules apply to every contributor, automated coding agent and future task. They supersede conflicting historical task plans unless the repository owner explicitly changes them.

## Language policy (mandatory)
- Rust is the only language for new game-engine code: physics, collisions, vehicles, ECS, NPC behavior, navigation, world simulation, procedural generation, architecture/layout, rendering, asset loading and asset-processing tools. Use Rust/WASM for browser delivery; evaluate native Rust rendering (wgpu/Bevy) through measured acceptance gates.
- Go is the only language for new backend, HTTP API, persistence, authoritative economy/business logic, authentication, server infrastructure and server-side utilities.
- Do not author new JavaScript or TypeScript application logic, game logic, rendering systems, tooling or tests. Do not expand the existing JS prototype.
- Existing JS is frozen legacy compatibility code. Minimal edits are allowed ONLY when necessary to replace it with Rust/Go, connect generated WASM bindings, fix a migration regression, or preserve a working fallback during cutover. Explain every exception in the PR; no new functionality in glue. Generated wasm-bindgen JS is an artifact, not an implementation language. Browser APIs may require this minimal bridge; prefer Rust web-sys bindings.
- HTML/CSS, JSON, TOML, YAML and other declarative data/configuration are permitted. Shaders in WGSL are permitted. Third-party dependencies may contain JS internally; do not introduce JS-based game engines as a new architectural dependency.
- New engine tests and asset tools must be Rust; new server tests must be Go. Existing JS regression tests can run unchanged until equivalent replacements exist.

## Migration order
1. Freeze V0.16 JavaScript feature development. Inventory the existing JS subsystems and establish Rust crate boundaries, pinned dependencies and reproducible native/WASM builds.
2. Port deterministic physics and layout first, preserving existing behavior and fixtures. Establish parity for movement, collisions, vehicle dynamics and entrances before switching.
3. Port world simulation and asset/architecture systems; migrate renderer and browser interaction incrementally. Reuse verified GLB assets and declarative layout data, not a second JS implementation.
4. Preserve existing Go backend, service IDs, saves, playable fallback and free hosting. Remove legacy code only after measured equivalent functionality.
5. Resume hero-block visual expansion in Rust after migration gate. No production deployment or merge of incomplete previews.

## Evidence and review
- Run cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test, reproducible WASM build and go test ./... as applicable. Record exact commands, results, browser screenshots and measured performance. Use NOT MEASURED when unavailable.
- No claim that Rust is faster without a comparable benchmark. Keep the existing Ocean Drive art direction and asset provenance rules.
- PR review must reject new handwritten JS/TS outside the narrow migration exception above; add an automated language-policy diff gate as part of the first migration task.
