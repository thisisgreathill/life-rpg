# 3D city and Sculta asset pipeline

The browser contains an original perspective-projected polygon renderer (Canvas2D, not WebGL), movement, building collision, camera rotation, and navigation into existing game modules. No database or external browser script.

Sculta v0.4.6 (GPL-3.0-or-later; https://github.com/wrong-nebula/sculta) is a separate optional build-time model generator, not linked to Go or shipped to browsers. Run `npm install`, `npm run city:assets`, `npm run city:check`, `go test ./...`. Commit the generated mesh manifest. The empty manifest selects a labeled procedural preview. Actual Sculta generation is not measured; npm is inaccessible in the authoring environment. Review upstream license and asset rights before commercial distribution.

## V0.10 Living Streets
Pinned Three.js 0.170.0 is loaded from jsDelivr on the client for WebGL rendering; an independent Canvas2D preview is used if initialization fails. Geometry is authored procedurally: distinct buildings, windows, landscaping, traffic, moving NPCs, articulated avatar, perspective follow camera, shadows. No generated Sculta mesh is claimed. No server-side GPU needed. CDN availability, real-device frame rate and appearance are unverified.

## V0.12 City Life
Drive the teal car near the central plaza (G). If no car is owned, it is a labeled demo loaner. WASD accelerates/reverses/steers, Shift brakes; stop before exiting. E near a building opens a furnished, walkable room with collision; E near the room exit returns outside; Open services links the existing game modules. Eight street NPCs offer scripted choices and store local dialogue history separately from existing reputation. This is a prototype: no car-to-car collisions, distinct vehicle meshes, seamless building doors, or live browser verification.

## V0.13 Ocean Drive
Original procedural geometry and materials: gradient sky with sun, environment reflection map, asphalt/stone textures, facade detail, palm trees, waterfront skyline, cafe terraces, traffic lights, sculpted vehicle meshes and rounded articulated people. L toggles sunset/day/night. Waterfront is scenery beyond existing traversable boundaries. No GTA assets, no external commercial model pack, no photorealistic claim. Actual visual quality, browser GPU performance and model rendering not yet measured.

## V0.14 Physics
Fixed 120 Hz step, 9.81 m/s² gravity, circle-vs-AABB and three-circle car footprint, bicycle steering, rolling resistance, braking, moving street obstacles, pushable bins, jointed knees and elbows and procedural bump textures. This is a simplified planar custom physics simulation, not a general rigid-body engine. Automated pure-math checks: `node scripts/test-city-physics.mjs`. Browser FPS and visuals are not measured. No new runtime dependency.

## V0.15 Real Asset Preview
Uses pinned Rocketbox-derived GLBs via avatar-studio, MIT notices served from /static/asset-credits.txt. The 13 MB player and 12 MB NPC source models are fetched lazily, cloned with SkeletonUtils and played with Idle/Walk AnimationMixer clips. Running speeds up walk; no separate run/jump clip. Poly Haven CC0 maps are resolved via the public files API and applied as diffuse/normal/roughness. Asset status reports actual successful loads, procedural fallbacks stay visible on failure. Optional SSAO via Three.js 0.170.0. External assets were not downloadable in the authoring environment; CORS, appearance and browser performance remain unverified. No GTA assets used.

## V0.16 — planned architecture work
See [implementation tasks](city/V016-TASKS.md) and [asset candidates](city/V016-ASSET-CANDIDATES.json). Documentation only; no visual changes yet.
