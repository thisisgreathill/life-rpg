package web
import("testing";"net/http/httptest";"encoding/json";"strings")
func TestCityArchitectureRoutes(t *testing.T){
for _,p:=range []string{"/static/city/architecture.js","/static/city/hero-block.json","/static/city/manifest.json"}{
w:=httptest.NewRecorder();if !serveCityAsset(w,httptest.NewRequest("GET",p,nil))||w.Code!=200{t.Fatalf("%s: %d",p,w.Code)}
if strings.HasSuffix(p,".json")&&!json.Valid(w.Body.Bytes()){t.Fatalf("bad JSON: %s",p)}
}
for _,p:=range []string{"/static/city/../index.html","/static/city/unknown.glb"}{w:=httptest.NewRecorder();serveCityAsset(w,httptest.NewRequest("GET",p,nil));if w.Code!=404{t.Fatalf("expected 404: %s",p)}}
w:=httptest.NewRecorder();serveCityAsset(w,httptest.NewRequest("POST","/static/city/hero-block.json",nil));if w.Code!=405{t.Fatal("expected 405")}
}
