package web

import (
    "embed"
    "net/http"
    "strings"
    "bytes"
    "crypto/sha256"
    "encoding/hex"
    "fmt"
    "sync"
    "time"
)

//go:embed city/architecture.js city/hero-block.json city/manifest.json city/assets/urban-facade-c005a75d1636/*.part city/assets/CREDITS.txt
var cityArchitecture embed.FS

//go:embed city3d.js
var cityScript []byte

//go:embed city-controls.js
var cityControls []byte

//go:embed asset-credits.txt
var assetCredits []byte

//go:embed city-physics.js
var cityPhysics []byte

//go:embed city-webgl.js
var cityWebGL []byte

//go:embed city-meshes.json
var cityMeshes []byte

const facadeHash = "c005a75d163662fdc6a7107b0c6778b91a2c9fda17428bfb039f9a19f3fcd9ab"
const facadeURL = "/static/city/assets/urban-facade-c005a75d1636.glb"
var facadeOnce sync.Once
var facadeData []byte
var facadeErr error

func loadFacade() ([]byte,error) {
    facadeOnce.Do(func(){
        var data []byte
        for i:=0;i<8;i++ {
            name:=fmt.Sprintf("city/assets/urban-facade-c005a75d1636/%03d.part",i)
            b,err:=cityArchitecture.ReadFile(name)
            if err!=nil {facadeErr=err;return}
            data=append(data,b...)
        }
        sum:=sha256.Sum256(data)
        if len(data)!=6317872 || hex.EncodeToString(sum[:])!=facadeHash {
            facadeErr=fmt.Errorf("embedded facade integrity check failed");return
        }
        facadeData=data
    })
    return facadeData,facadeErr
}

func serveCityAsset(w http.ResponseWriter,r *http.Request) bool {
    if serveEngineAsset(w,r) {return true}
    if serveRustPreview(w,r) {return true}
    if serveDressingAsset(w,r) {return true}
    if r.URL.Path==facadeURL {
        if r.Method!="GET" && r.Method!="HEAD" {w.WriteHeader(http.StatusMethodNotAllowed);return true}
        data,err:=loadFacade()
        if err!=nil {http.Error(w,"asset unavailable",500);return true}
        w.Header().Set("Content-Type","model/gltf-binary")
        w.Header().Set("Cache-Control","public, max-age=31536000, immutable")
        w.Header().Set("ETag",`"`+facadeHash+`"`)
        http.ServeContent(w,r,"urban-facade.glb",time.Time{},bytes.NewReader(data))
        return true
    }
    if strings.HasPrefix(r.URL.Path,"/static/city/") {
        var name,mime string
        switch r.URL.Path {
        case "/static/city/architecture.js": name="city/architecture.js";mime="text/javascript; charset=utf-8"
        case "/static/city/hero-block.json": name="city/hero-block.json";mime="application/json"
        case "/static/city/manifest.json": name="city/manifest.json";mime="application/json"
        case "/static/city/assets/CREDITS.txt": name="city/assets/CREDITS.txt";mime="text/plain; charset=utf-8"
        default: http.NotFound(w,r);return true
        }
        if r.Method!="GET" && r.Method!="HEAD" {w.WriteHeader(http.StatusMethodNotAllowed);return true}
        data,err:=cityArchitecture.ReadFile(name);if err!=nil{http.Error(w,"asset unavailable",500);return true}
        w.Header().Set("Content-Type",mime)
        if r.Method=="GET"{_,_=w.Write(data)}
        return true
    }
    var content []byte
    var mime string
    switch r.URL.Path {
    case "/static/city3d.js":
        content=cityScript
        mime="text/javascript; charset=utf-8"
    case "/static/city-controls.js":
        content=cityControls
        mime="text/javascript; charset=utf-8"
    case "/static/asset-credits.txt":
        content=assetCredits
        mime="text/plain; charset=utf-8"
    case "/static/city-physics.js":
        content=cityPhysics
        mime="text/javascript; charset=utf-8"
    case "/static/city-webgl.js":
        content=cityWebGL
        mime="text/javascript; charset=utf-8"
    case "/static/city-meshes.json":
        content=cityMeshes
        mime="application/json"
    default:
        return false
    }
    if r.Method!="GET" && r.Method!="HEAD" {
        w.WriteHeader(http.StatusMethodNotAllowed)
        return true
    }
    w.Header().Set("Content-Type",mime)
    if r.Method=="GET"{_,_=w.Write(content)}
    return true
}
