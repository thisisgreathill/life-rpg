package browser

import (
	"bytes"
	"context"
	"image/png"
	"os"
	"testing"
	"time"

	"github.com/chromedp/chromedp"
)

// Test the existing playable renderer, not the experimental WebGPU page.
func TestPlayableRustDressing(t *testing.T) {
	base := os.Getenv("ENGINE_SERVER_URL")
	chrome := os.Getenv("CHROME_BIN")
	if base == "" || chrome == "" {
		t.Fatal("ENGINE_SERVER_URL and CHROME_BIN required")
	}
	opts := append([]chromedp.ExecAllocatorOption{}, chromedp.DefaultExecAllocatorOptions[:]...)
	opts = append(opts,
		chromedp.ExecPath(chrome),
		chromedp.WindowSize(1280, 900),
		chromedp.Flag("enable-unsafe-swiftshader", true),
		chromedp.Flag("use-angle", "swiftshader"),
	)
	alloc, stop := chromedp.NewExecAllocator(context.Background(), opts...)
	defer stop()
	ctx, cancel := chromedp.NewContext(alloc)
	defer cancel()
	ctx, deadline := context.WithTimeout(ctx, 90*time.Second)
	defer deadline()
	var state string
	var shot []byte
	err := chromedp.Run(ctx,
		chromedp.Navigate(base+"/#world3d"),
		chromedp.WaitVisible("#city-view[data-rust-dressing]", chromedp.ByQuery),
		chromedp.AttributeValue("#city-view", "data-rust-dressing", &state, nil, chromedp.ByQuery),
		chromedp.Sleep(600*time.Millisecond),
		chromedp.Screenshot("#city-view", &shot, chromedp.ByQuery),
	)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile("browser-playable.png", shot, 0644); err != nil {
		t.Fatal(err)
	}
	if state != "ready" {
		t.Fatalf("Rust GLB not attached to playable city: %s", state)
	}
	img, err := png.Decode(bytes.NewReader(shot))
	if err != nil {
		t.Fatal(err)
	}
	count := sampledColors(img)
	if count < 40 {
		t.Fatalf("playable canvas has %d colors", count)
	}
	t.Logf("Playable city loaded Rust architecture; canvas %v, %d sampled colors", img.Bounds(), count)
}
