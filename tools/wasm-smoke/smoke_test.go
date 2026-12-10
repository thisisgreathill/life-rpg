package smoke

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"io"
	"math"
	"net/http"
	"os"
	"testing"
	"time"

	"github.com/tetratelabs/wazero"
)

func TestServedRustWASM(t *testing.T) {
	base := os.Getenv("ENGINE_SERVER_URL")
	if base == "" {
		t.Fatal("ENGINE_SERVER_URL is required")
	}
	client := &http.Client{Timeout: 10 * time.Second}
	get := func(path, mime string) []byte {
		t.Helper()
		resp, err := client.Get(base + path)
		if err != nil {
			t.Fatal(err)
		}
		defer resp.Body.Close()
		if resp.StatusCode != 200 || resp.Header.Get("Content-Type") != mime {
			t.Fatalf("%s: HTTP %d, MIME %s", path, resp.StatusCode, resp.Header.Get("Content-Type"))
		}
		body, err := io.ReadAll(io.LimitReader(resp.Body, 8*1024*1024+1))
		if err != nil || len(body) > 8*1024*1024 {
			t.Fatalf("invalid response: %v", err)
		}
		return body
	}
	var manifest struct {
		ABI int `json:"abi"`
		URL string `json:"url"`
		SHA256 string `json:"sha256"`
		Bytes int `json:"bytes"`
	}
	if err := json.Unmarshal(get("/static/city/engine.json", "application/json"), &manifest); err != nil {
		t.Fatal(err)
	}
	if manifest.ABI != 1 || manifest.URL != "/static/city/engine.wasm" {
		t.Fatalf("unexpected manifest: %+v", manifest)
	}
	binary := get(manifest.URL, "application/wasm")
	sum := sha256.Sum256(binary)
	if manifest.Bytes != len(binary) || manifest.SHA256 != hex.EncodeToString(sum[:]) {
		t.Fatal("served WASM integrity mismatch")
	}
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	runtime := wazero.NewRuntimeWithConfig(ctx, wazero.NewRuntimeConfigInterpreter().WithCloseOnContextDone(true))
	defer runtime.Close(ctx)
	module, err := runtime.Instantiate(ctx, binary)
	if err != nil {
		t.Fatal(err)
	}
	call := func(name string, args ...uint64) uint64 {
		t.Helper()
		fn := module.ExportedFunction(name)
		if fn == nil {
			t.Fatalf("missing export: %s", name)
		}
		out, err := fn.Call(ctx, args...)
		if err != nil || len(out) != 1 {
			t.Fatalf("%s: %v, %v", name, out, err)
		}
		return out[0]
	}
	f := math.Float64bits
	value := func(name string, field uint64) float64 {
		return math.Float64frombits(call(name, field))
	}
	eq := func(actual, expected uint64) {
		t.Helper()
		if actual != expected {
			t.Fatalf("got %d, want %d", actual, expected)
		}
	}
	near := func(actual, expected float64) {
		t.Helper()
		if math.IsNaN(actual) || math.Abs(actual-expected) > 1e-8 {
			t.Fatalf("got %.15f, want %.15f", actual, expected)
		}
	}
	eq(call("life_abi_version"), 1)
	eq(call("life_world_reset", f(-100), f(100), f(-100), f(100)), 1)
	eq(call("life_add_rect", f(0), f(9), f(8), f(1)), 1)
	eq(call("life_car_reset", f(0), f(9), f(0)), 0)
	eq(call("life_car_reset", f(0), f(0), f(0)), 1)
	for i := 0; i < 600; i++ {
		eq(call("life_car_advance", f(1.0/60), f(1), f(0), 0), 2)
	}
	near(value("life_car_state", 1), 6.3799355928141)
	near(value("life_car_state", 2), 0)
	t.Logf("vehicle stopped at z=%.12f after 1200 WASM physics ticks", value("life_car_state", 1))
	eq(call("life_vertical_reset", f(0)), 1)
	peak := 0.0
	for i := 0; i < 240; i++ {
		jump := uint64(0)
		if i == 0 {
			jump = 1
		}
		eq(call("life_vertical_tick", jump, f(0)), 1)
		peak = math.Max(peak, value("life_vertical_state", 0))
	}
	near(peak, 0.5923312500000001)
	near(value("life_vertical_state", 0), 0)
	t.Logf("jump peak %.12f m; artifact %d bytes; SHA256 %s", peak, len(binary), manifest.SHA256)

	// Use the actual served layout, rather than a second hand-maintained fixture.
	var layout struct {
		Bounds [4]float64
		Placements []struct {
			ID string
			X, Z, W, D float64
			Entry struct { X, Z float64 }
		}
	}
	if err := json.Unmarshal(get("/static/city/hero-block.json", "application/json"), &layout); err != nil {
		t.Fatal(err)
	}
	if len(layout.Placements) != 8 {
		t.Fatalf("expected 8 placements, got %d", len(layout.Placements))
	}
	eq(call("life_world_reset", f(layout.Bounds[0]), f(layout.Bounds[1]), f(layout.Bounds[2]), f(layout.Bounds[3])), 1)
	eq(call("life_street_count"), 292)
	sidewalks := 0
	for i := uint64(0); i < 292; i++ {
		kind := math.Float64frombits(call("life_street_field", i, 0))
		if kind == 1 {
			sidewalks++
			w := math.Float64frombits(call("life_street_field", i, 3))
			d := math.Float64frombits(call("life_street_field", i, 4))
			if math.Min(w, d) < 1.8-1e-8 {
				t.Fatal("narrow sidewalk")
			}
		}
	}
	if sidewalks != 40 {
		t.Fatalf("expected 40 sidewalk rectangles, got %d", sidewalks)
	}
	for _, b := range layout.Placements {
		eq(call("life_building_clear", f(b.X), f(b.Z), f(b.W), f(b.D)), 1)
		eq(call("life_entry_on_sidewalk", f(b.Entry.X), f(b.Entry.Z)), 1)
		eq(call("life_add_rect", f(b.X), f(b.Z), f(b.W), f(b.D)), 1)
	}
	for _, b := range layout.Placements {
		eq(call("life_free_circle", f(b.X), f(b.Z), f(.32)), 0)
		eq(call("life_free_circle", f(b.Entry.X), f(b.Entry.Z), f(.32)), 1)
	}
	checks := 0
	for _, road := range []float64{-9.75, 9.75} {
		for step := 0; step <= 232; step++ {
			v := -29 + float64(step)/4
			for _, off := range []float64{-4.38, -3.8, -3.22, 3.22, 3.8, 4.38} {
				eq(call("life_free_circle", f(road+off), f(v), f(.32)), 1)
				eq(call("life_free_circle", f(v), f(road+off), f(.32)), 1)
				checks += 2
			}
		}
	}
	t.Logf("Rust WASM layout: %d buildings, %d street parts, %d sidewalks, %d pedestrian samples", len(layout.Placements), 292, sidewalks, checks)
}
