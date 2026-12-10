package web

import (
	"encoding/binary"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"os"
	"testing"
)

func TestDressingAsset(t *testing.T) {
	rec := httptest.NewRecorder()
	serveCityAsset(rec, httptest.NewRequest(http.MethodGet, "/static/city/ocean-drive.glb", nil))
	if rec.Code == http.StatusNotFound && os.Getenv("REQUIRE_RUST_DRESSING") != "1" {
		return
	}
	if rec.Code != http.StatusOK || rec.Header().Get("Content-Type") != "model/gltf-binary" {
		t.Fatalf("dressing route: %d %s", rec.Code, rec.Header().Get("Content-Type"))
	}
	b := rec.Body.Bytes()
	n := int(binary.LittleEndian.Uint32(b[12:16]))
	if n < 2 || n > len(b)-28 {
		t.Fatal("invalid GLB JSON chunk")
	}
	var model struct {
		Accessors []struct {
			Count int `json:"count"`
		} `json:"accessors"`
	}
	if err := json.Unmarshal(b[20:20+n], &model); err != nil {
		t.Fatal(err)
	}
	if len(model.Accessors) != 4 || model.Accessors[0].Count < 10000 || model.Accessors[3].Count%3 != 0 {
		t.Fatal("unexpected dressing geometry")
	}
	t.Logf("Rust dressing: %d vertices, %d triangles, %d bytes", model.Accessors[0].Count, model.Accessors[3].Count/3, len(b))
}
