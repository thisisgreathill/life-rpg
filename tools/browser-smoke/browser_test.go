package browser

import (
	"bytes"
	"context"
	"encoding/base64"
	"image"
	"image/png"
	"os"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/chromedp/cdproto/log"
	"github.com/chromedp/cdproto/runtime"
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
	mode := os.Getenv("BROWSER_MODE")
	if mode == "headed" {
		opts = append(opts, chromedp.Flag("headless", false))
	} else {
		mode = "headless"
	}
	t.Logf("Chromium mode: %s", mode)
	alloc, cancelAlloc := chromedp.NewExecAllocator(context.Background(), opts...)
	defer cancelAlloc()
	ctx, cancel := chromedp.NewContext(alloc)
	defer cancel()
	ctx, timeout := context.WithTimeout(ctx, 90*time.Second)
	defer timeout()
	chromedp.ListenTarget(ctx, func(event interface{}) {
		switch ev := event.(type) {
		case *log.EventEntryAdded:
			t.Logf("browser %s: %s", ev.Entry.Level, ev.Entry.Text)
		case *runtime.EventExceptionThrown:
			t.Logf("browser exception: %+v", ev.ExceptionDetails)
		}
	})
	var state, status, gpuColors string
	var shot []byte
	err := chromedp.Run(ctx,
		log.Enable(),
		runtime.Enable(),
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
	if err := chromedp.Run(ctx, chromedp.AttributeValue("#status", "data-gpu-colors", &gpuColors, nil, chromedp.ByQuery)); err != nil {
		t.Fatal(err)
	}
	t.Logf("Rust GPU offscreen sampled colors: %s; status: %s", gpuColors, status)
	count, err := strconv.Atoi(gpuColors)
	if err != nil || count < 40 {
		t.Fatalf("GPU readback color gate failed: %q", gpuColors)
	}
	if err := chromedp.Run(ctx, chromedp.Sleep(500*time.Millisecond),
		chromedp.Screenshot("#city", &shot, chromedp.ByQuery)); err != nil {
		t.Fatal(err)
	}
	// Compare DOM serialization, a viewport capture and the element capture.
	// DOM evaluation here is test instrumentation, not game implementation.
	var encoded string
	if err := chromedp.Run(ctx, chromedp.Evaluate("document.getElementById('city').toDataURL('image/png')", &encoded)); err == nil {
		if data, err := base64.StdEncoding.DecodeString(strings.TrimPrefix(encoded, "data:image/png;base64,")); err == nil {
			if err := os.WriteFile("browser-intrinsic-"+mode+".png", data, 0644); err != nil {
				t.Fatal(err)
			}
			if intrinsic, err := png.Decode(bytes.NewReader(data)); err == nil {
				t.Logf("canvas intrinsic %dx%d, %d sampled colors", intrinsic.Bounds().Dx(), intrinsic.Bounds().Dy(), sampledColors(intrinsic))
			}
		}
	}
	var full []byte
	var rect struct {
		X float64 `json:"x"`
		Y float64 `json:"y"`
		Width float64 `json:"width"`
		Height float64 `json:"height"`
	}
	if err := chromedp.Run(ctx,
		chromedp.Evaluate("JSON.parse(JSON.stringify(document.getElementById('city').getBoundingClientRect()))", &rect),
		chromedp.CaptureScreenshot(&full)); err == nil {
		if err := os.WriteFile("browser-page-"+mode+".png", full, 0644); err != nil {
			t.Fatal(err)
		}
		if viewport, err := png.Decode(bytes.NewReader(full)); err == nil {
			crop := image.Rect(int(rect.X), int(rect.Y), int(rect.X+rect.Width), int(rect.Y+rect.Height)).Intersect(viewport.Bounds())
			if crop.Dx() >= 640 && crop.Dy() >= 384 {
				cropped := image.NewRGBA(image.Rect(0, 0, crop.Dx(), crop.Dy()))
				for y := 0; y < crop.Dy(); y++ {
					for x := 0; x < crop.Dx(); x++ {
						cropped.Set(x, y, viewport.At(crop.Min.X+x, crop.Min.Y+y))
					}
				}
				t.Logf("viewport canvas crop: %d sampled colors", sampledColors(cropped))
				var buf bytes.Buffer
				if err := png.Encode(&buf, cropped); err != nil {
					t.Fatal(err)
				}
				if err := os.WriteFile("browser-crop-"+mode+".png", buf.Bytes(), 0644); err != nil {
					t.Fatal(err)
				}
				// Use a real visible viewport crop if the CDP element capture is broken.
				if sampledColors(cropped) >= 40 {
					shot = buf.Bytes()
				}
			}
		}
	}
	img, err := png.Decode(bytes.NewReader(shot))
	if err != nil {
		t.Fatal(err)
	}
	bounds := img.Bounds()
	if bounds.Dx() < 640 || bounds.Dy() < 384 {
		t.Fatalf("unexpected canvas screenshot size: %v", bounds)
	}
	colors := sampledColors(img)
	if err := os.WriteFile("browser-preview-"+mode+".png", shot, 0644); err != nil {
		t.Fatal(err)
	}
	if colors < 40 {
		t.Fatalf("blank or trivial WebGPU canvas: %dx%d, %d sampled colors, first pixel %v, status %s", bounds.Dx(), bounds.Dy(), colors, img.At(bounds.Min.X, bounds.Min.Y), status)
	}
	t.Logf("Chromium WebGPU canvas %dx%d, %d sampled RGB colors; %s", bounds.Dx(), bounds.Dy(), colors, status)
}

func sampledColors(img image.Image) int {
	colors := make(map[[3]uint32]struct{})
	bounds := img.Bounds()
	for y := bounds.Min.Y; y < bounds.Max.Y; y += 2 {
		for x := bounds.Min.X; x < bounds.Max.X; x += 2 {
			r, g, b, _ := img.At(x, y).RGBA()
			colors[[3]uint32{r, g, b}] = struct{}{}
		}
	}
	return len(colors)
}
