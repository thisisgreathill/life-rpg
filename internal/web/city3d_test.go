package web
import("net/http/httptest";"testing";"strings";"encoding/json")
func TestCityAssets(t *testing.T){
for _,p:=range []string{"/static/city3d.js","/static/city-meshes.json","/"}{
r:=httptest.NewRequest("GET",p,nil);w:=httptest.NewRecorder();Handler().ServeHTTP(w,r)
if w.Code!=200{t.Fatalf("%s: %d",p,w.Code)}
switch p{case "/static/city3d.js":if !strings.Contains(w.Body.String(),"requestAnimationFrame"){t.Fatal("missing renderer")}
case "/static/city-meshes.json":if !json.Valid(w.Body.Bytes()){t.Fatal("invalid mesh JSON")}
case "/":if !strings.Contains(w.Body.String(),"id=\"world3d\""){t.Fatal("missing 3D screen")}}
}}
