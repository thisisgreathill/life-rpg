package web

import (
	"net/http"
	"net/http/httptest"
	"os"
	"strings"
	"testing"
)

func TestRustPreviewRoutes(t *testing.T) {
	_, jsErr := engineAssets.ReadFile("engine_assets/renderer.js")
	_, wasmErr := engineAssets.ReadFile("engine_assets/renderer_bg.wasm")
	present := jsErr == nil && wasmErr == nil
	if os.Getenv("REQUIRE_RUST_PREVIEW") == "1" && !present {
		t.Fatal("generated renderer assets missing")
	}
	for _, tc := range []struct {
		path, mime string
	}{
		{"/static/city/rust-preview/", "text/html; charset=utf-8"},
		{"/static/city/rust-preview/renderer.js", "text/javascript; charset=utf-8"},
		{"/static/city/rust-preview/renderer_bg.wasm", "application/wasm"},
	} {
		rec := httptest.NewRecorder()
		if !serveCityAsset(rec, httptest.NewRequest(http.MethodGet, tc.path, nil)) {
			t.Fatalf("unhandled %s", tc.path)
		}
		if !present {
			if rec.Code != http.StatusNotFound {
				t.Fatalf("missing assets must fail closed: %s: %d", tc.path, rec.Code)
			}
			continue
		}
		if rec.Code != http.StatusOK || rec.Header().Get("Content-Type") != tc.mime {
			t.Fatalf("%s: HTTP %d MIME %s", tc.path, rec.Code, rec.Header().Get("Content-Type"))
		}
		if rec.Body.Len() == 0 {
			t.Fatalf("empty %s", tc.path)
		}
		if strings.HasSuffix(tc.path, "/") && !strings.Contains(rec.Body.String(), "renderer.js") {
			t.Fatal("preview bootstrap missing")
		}
		head := httptest.NewRecorder()
		serveCityAsset(head, httptest.NewRequest(http.MethodHead, tc.path, nil))
		if head.Code != http.StatusOK || head.Body.Len() != 0 {
			t.Fatalf("bad HEAD %s", tc.path)
		}
	}
	post := httptest.NewRecorder()
	serveCityAsset(post, httptest.NewRequest(http.MethodPost, "/static/city/rust-preview/", nil))
	if post.Code != http.StatusMethodNotAllowed {
		t.Fatal("POST unexpectedly accepted")
	}
}
