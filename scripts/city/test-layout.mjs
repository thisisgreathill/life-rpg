import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import "../../internal/web/city/architecture.js";
import "../../internal/web/city-physics.js";
const A=globalThis.NovaArchitecture,P=globalThis.NovaPhysics;
const l=A.validate(JSON.parse(await readFile(new URL("../../internal/web/city/hero-block.json",import.meta.url),"utf8")));
for(const p of l.placements){const parts=A.plan(p).parts;assert(parts.some(o=>o.tag==="shop-glass"));assert(parts.some(o=>o.tag==="lobby-backdrop"));assert(P.freeCircle(p.entry.x,p.entry.z,.32,l.placements,[],l.bounds));console.log(p.id,parts.length,"parts")}
const bad=JSON.parse(JSON.stringify(l));bad.placements[0].entry.z=18;assert.throws(()=>A.validate(bad));console.log("layout checks passed");

 // Road and sidewalk clearance: test full straight corridors and vehicle footprint.
const roads=A.streetPlan().roads,bounds=l.bounds,free=(x,z,r)=>P.freeCircle(x,z,r,l.placements,[],bounds);
for(const road of roads){
 for(let t=-29;t<=29;t+=.25){
  for(const off of [-4.38,-3.8,-3.22,3.22,3.8,4.38]){
   assert(free(road+off,t,.32),"vertical sidewalk blocked");
   assert(free(t,road+off,.32),"horizontal sidewalk blocked");
  }
  assert(P.carFree(road,t,0,free),"vertical vehicle corridor blocked");
  assert(P.carFree(t,road,Math.PI/2,free),"horizontal vehicle corridor blocked");
 }
}
for(const p of l.placements){
 assert(!free(p.x,p.z,.32),"building collider missing");
 for(let t=0;t<=1;t+=.1){
  const [dx,dz]=A.facing(p);
  assert(free(p.entry.x+dx*t*.5,p.entry.z+dz*t*.5,.32),"entry approach blocked: "+p.id);
 }
}
console.log("road, sidewalk, vehicle footprint and entry regression checks passed");

assert.equal(l.placements.length,8);
const invalid=JSON.parse(JSON.stringify(l));invalid.placements[0].facing="invalid";assert.throws(()=>A.validate(invalid));

const street=A.streetPlan(),asphalt=street.parts.filter(p=>p.tag==="asphalt");
assert.equal(street.half*2,5.5);
assert.equal(street.sidewalk,1.8);
assert.equal(street.curb,.15);
for(const p of street.parts)assert(p.w>0&&p.d>0);
for(let i=0;i<asphalt.length;i++)for(let j=i+1;j<asphalt.length;j++){
 const a=asphalt[i],b=asphalt[j];
 assert(!(Math.abs(a.x-b.x)<(a.w+b.w)/2-1e-8&&Math.abs(a.z-b.z)<(a.d+b.d)/2-1e-8),"overlapping asphalt");
}
for(const p of street.parts.filter(p=>p.tag==="crosswalk")){
 assert(asphalt.some(a=>Math.abs(p.x-a.x)+p.w/2<=a.w/2+1e-8&&Math.abs(p.z-a.z)+p.d/2<=a.d/2+1e-8),"crosswalk outside asphalt");
}
console.log("street geometry checks passed:",street.parts.length,"parts; sidewalk width",street.sidewalk,"m clear pavement (curb excluded)");

const sidewalks=street.parts.filter(p=>p.tag==="sidewalk");
const overlap=(a,b)=>Math.abs(a.x-b.x)<(a.w+b.w)/2-1e-8&&Math.abs(a.z-b.z)<(a.d+b.d)/2-1e-8;
for(const p of sidewalks){
 assert(Math.min(p.w,p.d)>=1.8-1e-8,"narrow pavement");
 for(const b of l.placements)assert(!overlap(p,b),"building overlaps pavement: "+b.id);
 for(const road of asphalt)assert(!overlap(p,road),"pavement overlaps road");
}
for(const b of l.placements)assert(sidewalks.some(p=>Math.abs(b.entry.x-p.x)<=p.w/2&&Math.abs(b.entry.z-p.z)<=p.d/2),"entry off pavement "+b.id);
console.log("clear pavement widths and all eight entry anchors passed");
