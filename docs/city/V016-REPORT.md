# V0.16A — Initial implementation report
PARTIAL / DRAFT. Three authored modular facades: coastal, modern, art deco; recessed ground floor glazing, display furniture, upper window openings, balcony rails and distinct crowns. Batched opaque meshes. No verified GLB import. Ready manifest empty. Existing bounds unchanged. Executed JavaScript syntax, layout validation, entry point collision test, malformed entry rejection. Counts:
- properties: 185 authored parts; 2222 estimated triangles; 8 material groups.
- mall: 95 authored parts; 1142 estimated triangles; 8 material groups.
- people: 130 authored parts; 1562 estimated triangles; 8 material groups.
NOT MEASURED: baseline screenshots, browser rendering, Go build, real FPS, source GLB. DNS failure in local container for github.com and api.polyhaven.com. Three placements not 8–12. Side walls have surface window panels. Do not merge or deploy before visual and functional acceptance. Next: actual assets, browser screenshots, expanded placements and regression tests.

## Real asset extraction
Read the pinned Poly Haven mirror GLB, 16,401,664 bytes, 147 nodes, 270,045 triangles, 12 embedded textures. Extracted five original modules (door, door wall, window, window wall, cornice), 8,337 triangles, 9 images, 6,317,872 bytes. Curated output SHA256 c005a75d163662fdc6a7107b0c6778b91a2c9fda17428bfb039f9a19f3fcd9ab. Source SHA256 242f3d6462c85f2179642fb244e71e3ba6ff2b7d9b80f923b2f12b8e966f20fb. Actual binary extraction executed in isolated JS runtime; GitHub connector bulk transfer exceeded call limit. Added repeatable offline import; binary not yet attached to branch. No runtime claim.
