package game
import "testing"
func TestProgress(t *testing.T){s:=State{};s.Advance("2026-12-05");for _,q:=range Quests{s.Complete(q.ID);s.Complete(q.ID)};v:=s.Snapshot();if v.XP!=160||v.Level!=2||v.Progress!=60{t.Fatal(v)};s.Advance("2026-12-06");s.Complete("work");if s.Snapshot().XP!=200{t.Fatal("daily reset")}}
