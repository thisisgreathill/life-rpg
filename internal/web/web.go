package web
import("net/http";"html/template";"time";"strconv";"strings";"encoding/json";"life-rpg/internal/game";_ "embed")
//go:embed index.html
var markup string
var page=template.Must(template.New("life").Parse(markup))
func Handler()http.Handler{return http.HandlerFunc(func(w http.ResponseWriter,r *http.Request){
w.Header().Set("Cache-Control","no-store");w.Header().Set("X-Content-Type-Options","nosniff");w.Header().Set("Referrer-Policy","no-referrer")
if serveCityAsset(w,r){return}
if r.URL.Path=="/api/v1/market"{marketQuotes(w,r);return}
if r.URL.Path!="/"&&r.URL.Path!="/api/v1/character"&&r.URL.Path!="/healthz"{http.NotFound(w,r);return}
if r.URL.Path=="/healthz"{w.Write([]byte("ok"));return}
s:=game.State{};if c,e:=r.Cookie("life_demo");e==nil{p:=strings.Split(c.Value,".");if len(p)==9{s.Day=p[0];s.Mask,_=strconv.Atoi(p[1]);s.Mask&=127;for i:=range s.Counts{n,_:=strconv.Atoi(p[i+2]);if n>=0&&n<=100000{s.Counts[i]=n}}}}
s.Advance(game.Day(time.Now()))
if r.Method=="POST"&&r.URL.Path=="/"{if r.Header.Get("Sec-Fetch-Site")=="cross-site"{http.Error(w,"forbidden",403);return};if o:=r.Header.Get("Origin");o!=""&&o!="https://"+r.Host&&o!="http://"+r.Host{http.Error(w,"forbidden",403);return};r.Body=http.MaxBytesReader(w,r.Body,1024);if r.ParseForm()!=nil||!s.Complete(r.FormValue("quest")){http.Error(w,"invalid",400);return};parts:=[]string{s.Day,strconv.Itoa(s.Mask)};for _,n:=range s.Counts{parts=append(parts,strconv.Itoa(n))};http.SetCookie(w,&http.Cookie{Name:"life_demo",Value:strings.Join(parts,"."),Path:"/",MaxAge:31536000,HttpOnly:true,Secure:r.TLS!=nil||r.Header.Get("X-Forwarded-Proto")=="https",SameSite:http.SameSiteStrictMode});http.Redirect(w,r,"/",303);return}
if r.Method!="GET"{http.Error(w,"method",405);return};v:=s.Snapshot();if r.URL.Path=="/api/v1/character"{w.Header().Set("Content-Type","application/json");json.NewEncoder(w).Encode(v);return};w.Header().Set("Content-Type","text/html; charset=utf-8");page.Execute(w,v)
})}
