package web

import (
	"bytes"
	"crypto/sha256"
	"embed"
	"encoding/hex"
	"encoding/json"
	"net/http"
	"time"
)

//go:embed engine_assets/*
var engineAssets embed.FS

const engineWASMURL = "/static/city/engine.wasm"
const engineManifestURL = "/static/city/engine.json"

type engineManifest struct {
	ABI    int    `json:"abi"`
	URL    string `json:"url"`
	SHA256 string `json:"sha256"`
	Bytes  int    `json:"bytes"`
}

func loadEngineAsset() ([]byte, engineManifest, bool) {
	data, err := engineAssets.ReadFile("engine_assets/life_engine.wasm")
	if err != nil || len(data) < 8 || len(data) > 8*1024*1024 ||
		!bytes.Equal(data[:8], []byte{0, 'a', 's', 'm', 1, 0, 0, 0}) {
		return nil, engineManifest{}, false
	}
	hash := sha256.Sum256(data)
	return data, engineManifest{
		ABI: 1, URL: engineWASMURL, SHA256: hex.EncodeToString(hash[:]), Bytes: len(data),
	}, true
}

func serveEngineAsset(w http.ResponseWriter, r *http.Request) bool {
	if r.URL.Path != engineWASMURL && r.URL.Path != engineManifestURL {
		return false
	}
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		w.Header().Set("Allow", "GET, HEAD")
		w.WriteHeader(http.StatusMethodNotAllowed)
		return true
	}
	data, manifest, ok := loadEngineAsset()
	if !ok {
		w.Header().Set("Cache-Control", "no-store")
		http.NotFound(w, r)
		return true
	}
	w.Header().Set("Cache-Control", "no-cache")
	w.Header().Set("X-Content-Type-Options", "nosniff")
	if r.URL.Path == engineManifestURL {
		body, err := json.Marshal(manifest)
		if err != nil {
			http.Error(w, "engine manifest unavailable", http.StatusInternalServerError)
			return true
		}
		w.Header().Set("Content-Type", "application/json")
		http.ServeContent(w, r, "engine.json", time.Time{}, bytes.NewReader(body))
		return true
	}
	w.Header().Set("Content-Type", "application/wasm")
	w.Header().Set("ETag", "\""+manifest.SHA256+"\"")
	http.ServeContent(w, r, "engine.wasm", time.Time{}, bytes.NewReader(data))
	return true
}
