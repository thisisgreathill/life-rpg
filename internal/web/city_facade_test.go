package web

import (
 "crypto/sha256"
 "encoding/hex"
 "encoding/binary"
 "net/http/httptest"
 "testing"
)
func TestFacadeBinary(t *testing.T){
 data,err:=loadFacade();if err!=nil{t.Fatal(err)}
 if len(data)!=6317872||string(data[:4])!="glTF"||binary.LittleEndian.Uint32(data[8:12])!=uint32(len(data)){t.Fatal("invalid GLB")}
 sum:=sha256.Sum256(data);if hex.EncodeToString(sum[:])!=facadeHash{t.Fatal("hash mismatch")}
 w:=httptest.NewRecorder();r:=httptest.NewRequest("GET",facadeURL,nil);r.Header.Set("Range","bytes=0-19");serveCityAsset(w,r);if w.Code!=206||w.Body.Len()!=20{t.Fatalf("range: %d, %d",w.Code,w.Body.Len())}
 w=httptest.NewRecorder();serveCityAsset(w,httptest.NewRequest("HEAD",facadeURL,nil));if w.Code!=200||w.Body.Len()!=0{t.Fatal("HEAD")}
}
