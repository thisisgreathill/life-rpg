package main
import("net/http";"os";"log";"time";"life-rpg/internal/web";_ "time/tzdata")
func main(){p:=os.Getenv("PORT");if p==""{p="8080"};s:=&http.Server{Addr:":"+p,Handler:web.Handler(),ReadHeaderTimeout:5*time.Second,ReadTimeout:15*time.Second,WriteTimeout:15*time.Second};log.Fatal(s.ListenAndServe())}
