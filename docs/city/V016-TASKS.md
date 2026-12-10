# V0.16 — Ocean Drive architecture overhaul
Status: READY FOR IMPLEMENTATION. No runtime change is implied by this document.
Goal: one convincing, playable coastal street at pedestrian eye level, not a larger low-detail city. Original art direction; no GTA assets or branding.

> **Mandatory migration gate:** [AGENTS.md](../../AGENTS.md) supersedes the historical JavaScript implementation choices below. Freeze new handwritten JS/TS. Port engine, rendering, layout and tooling to Rust/WASM; use Go for server code. Existing JS is compatibility-only until verified replacement. Resume visual feature work only after migration parity.

## Rules
- Preserve Go backend, existing save keys, quest/economy modules, free Render plan and Canvas fallback. No DB, paid assets, new hosting or deployment without tests.
- Reuse GLTFLoader/Three.js 0.170.0 initially. Do not generate another collection of identical boxes. Sculta is optional offline authoring for small original parts, not a runtime dependency.
- All visible hero buildings need reviewed GLB geometry or an authored modular facade kit with textured geometry and ground-floor openings. No placeholder counts toward delivery.
- Pin assets by hash; record per-asset origin, license, attribution, download size, triangle count, texture resolution, bounds and collider. CC0/MIT preferred; reject unclear provenance. No external hotlinks required for playable hero block.
- Keep existing eight district IDs and services working. Ship only verified tasks; report NOT MEASURED with reason for unavailable tests.

## Existing code
- internal/web/city-webgl.js: current scene, models, rendering, interaction, 120 Hz simulation integration.
- internal/web/city-physics.js: deterministic planar physics (keep).
- internal/web/city3d.js: fallback renderer (keep).
- internal/web/index.html: HUD and existing services, hash routes.
- internal/web/city3d.go: Go embedded asset routing.
- scripts/test-city-physics.mjs: existing math tests.
- docs/CITY-3D.md: historical implementation notes.
- render.yaml: free Go service; do not require Blender/npm on production server.

## Proposed files (create as tasks execute)
internal/web/city/manifest.json — validated ready-to-render assets only
internal/web/city/hero-block.json — placements, entries, collisions and material bindings
internal/web/city/architecture.js — GLB asset pool, instancing, LOD and placement
internal/web/city/street.js — props, street dressing and daylight/night material states
internal/web/city/interiors.js — room definitions and entry anchors
internal/web/city/assets/ — optimized self-contained GLBs and textures
scripts/city/import-assets.mjs — offline verified download/normalization and provenance
scripts/city/validate-assets.mjs — schema, hashes, glTF/GLB validity and budgets
scripts/city/test-layout.mjs — collider and entry accessibility checks
scripts/city/smoke-browser.mjs — Playwright browser and screenshot acceptance
docs/city/V016-ASSET-CANDIDATES.json — planning inventory (not a runtime manifest)
docs/city/V016-REPORT.md — actual measured results, screenshots, blockers
Use Go embed.FS and an allowlisted /static/city/ route; reject path traversal; correct MIME types; immutable hash-named assets, manifest cache revalidation. No secrets. Package scripts may be extended for offline tooling.

## Layout and dimensions
Coordinates in metres, Three.js Y-up, north = negative Z. Current world is roughly 68 x 64 m playable. First hero block fits existing footprint: southern commercial street between z=10 and 30, with Mall and Social Club at (0,18) and (18,18), residences at (-18,18). Upgrade these first; change remaining service buildings only after hero gate. Exact footprints and entrances must be generated from verified model bounds, not hardcoded assumptions.
- Build two street-facing rows with 8–12 visible buildings total as space permits; use 3–4 distinct silhouette families. Retain at least 1.8 m clear pedestrian paths, 2.75–3.25 m travel lanes, 0.15 m curbs; 2.8–3.6 m storey heights.
- If 8 buildings cannot fit without reducing pedestrian clearances or blocking the street, expand validated world bounds in a separate change. Don't squeeze buildings in.
- Place entries toward sidewalks, not rear walls. No visual object obstructs a doorway. Camera and vehicle collisions must reflect revised footprints.
- Preserve academy/jobs/exchange/gym/companies/properties/mall/people IDs; add decorative cafe/pharmacy/boutique fronts with no fabricated economy actions.
- Use realistic architectural hierarchy: base/ground floor, rhythm of upper levels, roof/parapet. Warm plaster, stone, muted pastel accents and dark metal; avoid uniformly saturated colors and giant floating labels.

## Asset shortlist (candidates, not downloaded or approved)
1. Poly Haven Modular Urban Apartments Facade — https://polyhaven.com/a/modular_urban_apartments_facade (CC0 source listing; inspect contents and optimization cost).
2. Mint Art Deco Skyscraper — https://mint.gg/free-3d-models/art-deco-skyscraper (publisher lists CC0; inspect geometry at pedestrian scale, provenance and rights before use).
3. Mint urban buildings collection — https://mint.gg/free-3d-models/collection/urban-buildings (candidate selection only; inspect each license and model).
4. Poly Haven models/materials/HDRI — https://polyhaven.com/; ambientCG Painted Plaster 006 — https://ambientcg.com/view?id=PaintedPlaster006; both list CC0. Download 1K/2K derivatives rather than 8K originals.
Use actual downloads and SHA256, glTF validator and rendered previews; reject billboard-only facades and assets whose textures bake unrealistic lighting. Never label AI-generated or procedural content as scanned.
Asset manifest entries require id, local URL, sha256, license, source URL, source revision if available, bytes, triangle count, bbox in metres, pivot, LOD IDs, collider bounds, material slots and status. A planning candidate never becomes ready until all fields verified.

## A — Hero Block (first PR, branch city/v016-a-hero-block)
A1 [ ] Baseline: capture identical three camera positions on V0.15 (eye level, sidewalk, overview), daytime and sunset. Record renderer.info, total transfer, device/browser, FPS/frame time p50/p95, console errors. Verify that V0.15 avatars and texture assets actually load.
A2 [ ] Review 2–3 candidates for each of three styles: art deco hotel/storefront, contemporary glass/stone office, coastal apartment. Import 8–12 visually distinct building placements with 3+ distinct approved base models, no identical copies adjacent. Bake transforms, scale in metres, texture color spaces, normals/tangents and pivots.
A3 [ ] Create modular kit: facade_artdeco_a/b/c, facade_modern_a/b/c, facade_residential_a/b, corner_a/b, roof_flat/roof_parapet, storefront_cafe/boutique/pharmacy/convenience/gym. Add balcony, AC, downpipe and awning as optional parts, instanced when reused. Names are design IDs, not claims of files already created.
A4 [ ] Use verified GLBs or authored modular kits in architecture.js; replace matching old building bodies only once asset ready; never overlay z-fighting legacy geometry. Use actual bounds to create colliders and entry anchors. Wire the 3 hero service IDs.
A5 [ ] Create street: sidewalks, curb, realistic lane markings, crossings, surface maps, consistent scale. Use 1K/2K photo PBR maps and material sharing. Add visible store window depth (not flat opaque blue panels), believable door heights and frame details.
A6 [ ] Run visual and functional gates below. No claim of photorealism until screenshots reviewed. Open PR to main; no deploy until gates pass.

## B — Street Dressing (branch city/v016-b-street-dressing)
Depends on A. [ ] Bench, bin, lamp, traffic signal, sign, palm, planter, kiosk, cafe table/chair, umbrella and parked-car model assets. [ ] Two cafe terraces and four to six storefronts. [ ] Shop signs and neon use fictional original names. [ ] Night emissive windows and lamp pool lighting; keep light budget. [ ] Scatter deterministic props with sidewalk clearance and collision categories. [ ] Test traffic and driving through intersections; no invisible walls or prop clipping. [ ] Capture identical camera screenshots day/night.

## C — Functional Interiors (branch city/v016-c-interiors)
Depends on A/B. [ ] Define door/entrance anchors; E near door, not anywhere along wall. [ ] Walkable mall/boutique, social cafe and apartment lobby; later gym and office. [ ] Reuse real furniture assets, no geometry intersecting aisles. [ ] Actual door opening animation or explicit loading transition; safe exterior spawn on exit. [ ] Services route to existing hash modules; no new real-money flows, no XP exploits. [ ] Test entering/exiting 20 times, keyboard/touch/first-person and vehicle restrictions, state retained.

## D — District Expansion (branch city/v016-d-expand)
Depends on A–C acceptance. [ ] Extend same validated asset pool to financial, commercial and residential districts. [ ] Stream chunks with shared GLB pool and deterministic placement. [ ] Update map, city bounds, traffic paths and physics colliders together. [ ] Measure memory and frame time after each added block. [ ] Only then consider marina or old town; 4 km² is later roadmap, not this release.

## Definition of done / proof
- Visual: screenshot comparisons same view and time; 3 street-level screenshots + overview + night. Review whether silhouettes, windows, scale, facade depth and materials are convincing; do not use concept art in place of screenshots. Human approval is required for final art quality.
- Technical: 0 uncaught browser errors in tested routes; each visible imported asset resolves HTTP 200 and parses successfully; asset-load failures reported distinctly, old fallback remains available. At least 8 actual distinct placements with 3 approved architecture families before calling hero block complete.
- Performance targets (not measurements): initial architecture assets <= 25 MB compressed transfer, <= 350k visible architecture triangles, <= 350 draw calls for architecture/props (record whole scene too). Aim 60 FPS desktop at 1080p and 30 FPS on named mobile device at 720p, p95 frame <= 16.7/33.3 ms respectively; report device, resolution, quality and actual readings over 60 seconds. If mobile unavailable, mark NOT MEASURED, not passed. Track GPU memory estimates and peak JS heap where supported. LOD based on distance with hysteresis; no new production paid service.
- Physics: existing fixed timestep and jump/vehicle tests pass; add collider/entry tests for each placement, sidewalk clearance and vehicle turning; verify at least one full walking and driving circuit, no wall crossing or camera inside building.
- Regression: existing service links, NPC interactions, camera, fullscreen, inventory/economy data remain functional. No paid dependencies.
- Commands: go test ./...; node scripts/test-city-physics.mjs; node --check internal/web/city-webgl.js; node scripts/city/validate-assets.mjs; node scripts/city/test-layout.mjs; node scripts/city/smoke-browser.mjs (after adding scripts). Record raw commands/output and exact commit in report. Build and deploy only once ready; verify live commit on Render separately.
