package web
import("encoding/json";"net/http";"time";"sync";"os";"net/url";"strconv";"math";"io")
type liveQuote struct{Cents int64 `json:"cents"`; Source string `json:"source"`; Time int64 `json:"time"`}
type quoteResponse struct{Quotes map[string]liveQuote `json:"quotes"`; StockConfigured bool `json:"stockConfigured"`; FetchedAt int64 `json:"fetchedAt"`}
var quoteMu sync.Mutex
var quoteCache quoteResponse
var quoteAttempt time.Time
var quoteClient=&http.Client{Timeout:4*time.Second}
func readQuoteURL(endpoint string, dst any)bool{req,e:=http.NewRequest("GET",endpoint,nil);if e!=nil{return false};req.Header.Set("Accept","application/json");req.Header.Set("User-Agent","LifeRPG/0.5");res,e:=quoteClient.Do(req);if e!=nil{return false};defer res.Body.Close();return res.StatusCode==200&&json.NewDecoder(io.LimitReader(res.Body,65536)).Decode(dst)==nil}
func quoteCents(v float64)int64{if math.IsNaN(v)||math.IsInf(v,0)||v<=0||v>1e8{return 0};return int64(math.Round(v*100))}
func marketQuotes(w http.ResponseWriter,r *http.Request){if r.Method!="GET"{http.Error(w,"method",405);return};quoteMu.Lock();if time.Since(quoteAttempt)<time.Minute{out:=quoteCache;quoteMu.Unlock();w.Header().Set("Content-Type","application/json");json.NewEncoder(w).Encode(out);return};quoteAttempt=time.Now();key:=os.Getenv("FINNHUB_API_KEY");out:=quoteResponse{Quotes:map[string]liveQuote{},StockConfigured:key!="",FetchedAt:time.Now().Unix()};var mu sync.Mutex;var wg sync.WaitGroup
for _,symbol:=range []string{"BTC","ETH","SOL"}{wg.Add(1);go func(s string){defer wg.Done();var v struct{Data struct{Amount string `json:"amount"`} `json:"data"`};if readQuoteURL("https://api.coinbase.com/v2/prices/"+s+"-USD/spot",&v){p,_:=strconv.ParseFloat(v.Data.Amount,64);if c:=quoteCents(p);c>0{mu.Lock();out.Quotes[s]=liveQuote{c,"Coinbase spot (retrieved)",time.Now().Unix()};mu.Unlock()}}}(symbol)}
if key!=""{for _,symbol:=range []string{"AAPL","MSFT","NVDA","TSLA","AMZN","SPY","V","GOOGL"}{wg.Add(1);go func(s string){defer wg.Done();var v struct{C float64 `json:"c"`;T int64 `json:"t"`};if readQuoteURL("https://finnhub.io/api/v1/quote?symbol="+s+"&token="+url.QueryEscape(key),&v){if c:=quoteCents(v.C);c>0&&v.T>0{mu.Lock();out.Quotes[s]=liveQuote{c,"Finnhub quote",v.T};mu.Unlock()}}}(symbol)}}
wg.Wait();quoteCache=out;quoteMu.Unlock();w.Header().Set("Content-Type","application/json");json.NewEncoder(w).Encode(out)}
