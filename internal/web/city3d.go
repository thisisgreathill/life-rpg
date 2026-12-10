package web

import (
    _ "embed"
    "net/http"
)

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

func serveCityAsset(w http.ResponseWriter,r *http.Request) bool {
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
