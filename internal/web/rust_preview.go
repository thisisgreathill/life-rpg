package web

import (
	"bytes"
	_ "embed"
	"net/http"
	"time"
)

//go:embed rust_preview.html
var rustPreviewHTML []byte

func serveRustPreview(w http.ResponseWriter, r *http.Request) bool {
	var mime, asset string
	switch r.URL.Path {
	case "/static/city/rust-preview/":
		mime = "text/html; charset=utf-8"
	case "/static/city/rust-preview/renderer.js":
		mime, asset = "text/javascript; charset=utf-8", "engine_assets/renderer.js"
	case "/static/city/rust-preview/renderer_bg.wasm":
		mime, asset = "application/wasm", "engine_assets/renderer_bg.wasm"
	default:
		return false
	}
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		w.Header().Set("Allow", "GET, HEAD")
		w.WriteHeader(http.StatusMethodNotAllowed)
		return true
	}
	w.Header().Set("Cache-Control", "no-store")
	w.Header().Set("X-Content-Type-Options", "nosniff")
	// Fail closed unless both generated artifacts are embedded.
	js, jsErr := engineAssets.ReadFile("engine_assets/renderer.js")
	wasm, wasmErr := engineAssets.ReadFile("engine_assets/renderer_bg.wasm")
	if jsErr != nil || wasmErr != nil || len(js) == 0 || len(wasm) < 8 ||
		!bytes.Equal(wasm[:8], []byte{0, 'a', 's', 'm', 1, 0, 0, 0}) {
		http.NotFound(w, r)
		return true
	}
	data := rustPreviewHTML
	if asset == "engine_assets/renderer.js" {
		data = js
	} else if asset == "engine_assets/renderer_bg.wasm" {
		data = wasm
	}
	w.Header().Set("Content-Type", mime)
	http.ServeContent(w, r, "", time.Time{}, bytes.NewReader(data))
	return true
}
