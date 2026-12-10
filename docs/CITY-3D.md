# 3D city and Sculta asset pipeline

The browser contains an original perspective-projected polygon renderer (Canvas2D, not WebGL), movement, building collision, camera rotation, and navigation into existing game modules. No database or external browser script.

Sculta v0.4.6 (GPL-3.0-or-later; https://github.com/wrong-nebula/sculta) is a separate optional build-time model generator, not linked to Go or shipped to browsers. Run `npm install`, `npm run city:assets`, `npm run city:check`, `go test ./...`. Commit the generated mesh manifest. The empty manifest selects a labeled procedural preview. Actual Sculta generation is not measured; npm is inaccessible in the authoring environment. Review upstream license and asset rights before commercial distribution.

## V0.10 Living Streets
Pinned Three.js 0.170.0 is loaded from jsDelivr on the client for WebGL rendering; an independent Canvas2D preview is used if initialization fails. Geometry is authored procedurally: distinct buildings, windows, landscaping, traffic, moving NPCs, articulated avatar, perspective follow camera, shadows. No generated Sculta mesh is claimed. No server-side GPU needed. CDN availability, real-device frame rate and appearance are unverified.
