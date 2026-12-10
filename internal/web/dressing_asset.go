package web

import (
	"bytes"
	"encoding/binary"
	"net/http"
	"time"
)

func serveDressingAsset(w http.ResponseWriter, r *http.Request) bool {
	if r.URL.Path != "/static/city/ocean-drive.glb" {
		return false
	}
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		w.Header().Set("Allow", "GET, HEAD")
		w.WriteHeader(http.StatusMethodNotAllowed)
		return true
	}
	data, err := engineAssets.ReadFile("engine_assets/ocean-drive.glb")
	if err != nil || len(data) < 28 || len(data) > 8*1024*1024 ||
		!bytes.Equal(data[:4], []byte("glTF")) ||
		binary.LittleEndian.Uint32(data[4:8]) != 2 ||
		int(binary.LittleEndian.Uint32(data[8:12])) != len(data) {
		http.NotFound(w, r)
		return true
	}
	w.Header().Set("Content-Type", "model/gltf-binary")
	w.Header().Set("Cache-Control", "no-cache")
	w.Header().Set("X-Content-Type-Options", "nosniff")
	http.ServeContent(w, r, "ocean-drive.glb", time.Time{}, bytes.NewReader(data))
	return true
}
