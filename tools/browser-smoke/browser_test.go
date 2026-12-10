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

func TestRustWebGPUPreview(t *testing.T) {
	base := os.Getenv("ENGINE_SERVER_URL")
	chrome := os.Getenv("CHROME_BIN")
	if base == "" || chrome == "" {
		t.Fatal("ENGINE_SERVER_URL and CHROME_BIN required")
	}
	opts := append([]chromedp.ExecAllocatorOption{}, chromedp.DefaultExecAllocatorOptions[:]...)
	opts = append(opts,
		chromedp.ExecPath(chrome),
		chromedp.WindowSize(1280, 900),
		chromedp.Flag("enable-unsafe-webgpu", true),
		chromedp.Flag("enable-unsafe-swiftshader", true),
		chromedp.Flag("use-angle", "swiftshader"),
		chromedp.Flag("use-webgpu-adapter", "swiftshader"),
	)
	alloc, cancelAlloc := chromedp.NewExecAllocator(context.Background(), opts...)
	defer cancelAlloc()
	ctx, cancel := chromedp.NewContext(alloc)
	defer cancel()
	ctx, timeout := context.WithTimeout(ctx, 90*time.Second)
	defer timeout()
	var state, status string
	var shot []byte
	err := chromedp.Run(ctx,
		chromedp.Navigate(base+"/static/city/rust-preview/"),
		chromedp.WaitVisible("#status[data-state=ready], #status[data-state=error]", chromedp.ByQuery),
		chromedp.AttributeValue("#status", "data-state", &state, nil, chromedp.ByQuery),
		chromedp.Text("#status", &status, chromedp.ByQuery),
	)
	if err != nil {
		t.Fatal(err)
	}
	if state != "ready" {
		t.Fatalf("renderer not ready: %s (%s)", state, status)
	}
	if err := chromedp.Run(ctx, chromedp.Sleep(500*time.Millisecond),
		chromedp.Screenshot("#city", &shot, chromedp.ByQuery)); err != nil {
		t.Fatal(err)
	}
	img, err := png.Decode(bytes.NewReader(shot))
	if err != nil {
		t.Fatal(err)
	}
	bounds := img.Bounds()
	if bounds.Dx() < 640 || bounds.Dy() < 384 {
		t.Fatalf("unexpected canvas screenshot size: %v", bounds)
	}
	colors := make(map[[3]uint32]struct{})
	for y := bounds.Min.Y; y < bounds.Max.Y; y += 2 {
		for x := bounds.Min.X; x < bounds.Max.X; x += 2 {
			r, g, b, _ := img.At(x, y).RGBA()
			colors[[3]uint32{r, g, b}] = struct{}{}
		}
	}
	if len(colors) < 40 {
		t.Fatalf("blank or trivial WebGPU canvas: %d sampled colors", len(colors))
	}
	if err := os.WriteFile("browser-preview.png", shot, 0644); err != nil {
		t.Fatal(err)
	}
	t.Logf("Chromium WebGPU canvas %dx%d, %d sampled RGB colors; %s", bounds.Dx(), bounds.Dy(), len(colors), status)
}
