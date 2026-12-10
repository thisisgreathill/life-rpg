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
}
