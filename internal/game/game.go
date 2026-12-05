package game
import "time"
type Quest struct{ID,Name,Skill string;XP int}
var Quests=[]Quest{{"work","60 dakika odaklı proje","Business",40},{"finance","Gelir ve giderleri kaydet","Finance",20},{"sport","30 dakika hareket veya spor","Fitness",30},{"care","Kişisel bakım rutinini tamamla","Appearance",15},{"mind","10 dakika meditasyon","Focus",15},{"learn","20 dakika yeni beceri öğren","Education",20},{"rest","Dinlenme ve uyku planını uygula","Health",20}}
type State struct{Day string;Mask int;Counts [7]int}
type Row struct{Quest;Total int;Done bool;Rank string}
type View struct{Day string;XP,Level,Progress int;Rows []Row;Awards []string}
func(s *State) Advance(day string){if s.Day!=day{s.Day=day;s.Mask=0}}
func(s *State) Complete(id string)bool{for i,q:=range Quests{if q.ID==id{if s.Mask&(1<<i)==0&&s.Counts[i]<100000{s.Counts[i]++;s.Mask|=1<<i};return true}};return false}
func(s State) Snapshot()View{v:=View{Day:s.Day};for i,q:=range Quests{x:=s.Counts[i]*q.XP;v.XP+=x;rank:="Beginner";if x>=1500{rank="Expert"}else if x>=500{rank="Advanced"}else if x>=100{rank="Practitioner"};v.Rows=append(v.Rows,Row{q,x,s.Mask&(1<<i)!=0,rank})};v.Level=1+v.XP/100;v.Progress=v.XP%100;if v.XP>0{v.Awards=append(v.Awards,"First Step")};if v.XP>=1000{v.Awards=append(v.Awards,"Momentum")};if s.Counts[2]>=10{v.Awards=append(v.Awards,"Active Life")};return v}
func Day(now time.Time)string{loc,e:=time.LoadLocation("Asia/Manila");if e!=nil{loc=time.FixedZone("PHT",28800)};return now.In(loc).Format("2006-01-02")}
