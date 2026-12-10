package web

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"os"
	"testing"
)

func TestEngineAssetRoutes(t *testing.T) {
	request := func(method, path string, headers map[string]string) *httptest.ResponseRecorder {
		t.Helper()
		r := httptest.NewRequest(method, path, nil)
		for k, v := range headers {
			r.Header.Set(k, v)
		}
		w := httptest.NewRecorder()
		if !serveCityAsset(w, r) {
			t.Fatalf("route not handled: %s", path)
		}
		return w
	}
	if w := request(http.MethodPost, engineWASMURL, nil); w.Code != 405 {
		t.Fatalf("POST: %d", w.Code)
	}
	if w := request(http.MethodGet, "/static/city/engine_assets/README.md", nil); w.Code != 404 {
		t.Fatalf("unexpected public file: %d", w.Code)
	}
	w := request(http.MethodGet, engineWASMURL, nil)
	if w.Code == 404 && os.Getenv("REQUIRE_ENGINE_WASM") != "1" {
		if m := request(http.MethodGet, engineManifestURL, nil); m.Code != 404 {
			t.Fatalf("manifest without binary: %d", m.Code)
		}
		return
	}
	if w.Code != 200 || w.Header().Get("Content-Type") != "application/wasm" {
		t.Fatalf("WASM route: %d %s", w.Code, w.Header().Get("Content-Type"))
	}
	data := w.Body.Bytes()
	sum := sha256.Sum256(data)
	hash := hex.EncodeToString(sum[:])
	if len(data) < 8 || string(data[:4]) != "\x00asm" {
		t.Fatal("missing WASM magic")
	}
	etag := w.Header().Get("ETag")
	if etag != "\""+hash+"\"" {
		t.Fatal("incorrect ETag")
	}
	m := request(http.MethodGet, engineManifestURL, nil)
	var manifest engineManifest
	if m.Code != 200 || json.Unmarshal(m.Body.Bytes(), &manifest) != nil ||
		manifest.ABI != 1 || manifest.URL != engineWASMURL ||
		manifest.SHA256 != hash || manifest.Bytes != len(data) {
		t.Fatalf("manifest mismatch: %s", m.Body.String())
	}
	if h := request(http.MethodHead, engineWASMURL, nil); h.Code != 200 || h.Body.Len() != 0 {
		t.Fatal("HEAD response invalid")
	}
	if h := request(http.MethodGet, engineWASMURL, map[string]string{"If-None-Match": etag}); h.Code != 304 {
		t.Fatalf("conditional GET: %d", h.Code)
	}
	if h := request(http.MethodGet, engineWASMURL, map[string]string{"Range": "bytes=0-7"}); h.Code != 206 || h.Body.Len() != 8 {
		t.Fatalf("range response: %d, %d bytes", h.Code, h.Body.Len())
	}
}
