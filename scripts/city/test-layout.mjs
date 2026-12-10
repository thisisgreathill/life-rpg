import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import "../../internal/web/city/architecture.js";
import "../../internal/web/city-physics.js";
const A=globalThis.NovaArchitecture,P=globalThis.NovaPhysics;
const l=A.validate(JSON.parse(await readFile(new URL("../../internal/web/city/hero-block.json",import.meta.url),"utf8")));
for(const p of l.placements){const parts=A.plan(p).parts;assert(parts.some(o=>o.tag==="shop-glass"));assert(parts.some(o=>o.tag==="lobby-backdrop"));assert(P.freeCircle(p.entry.x,p.entry.z,.32,l.placements,[],l.bounds));console.log(p.id,parts.length,"parts")}
const bad=JSON.parse(JSON.stringify(l));bad.placements[0].entry.z=18;assert.throws(()=>A.validate(bad));console.log("layout checks passed");

 // Road and sidewalk clearance: test full straight corridors and vehicle footprint.
const roads=[-9,9],bounds=l.bounds,free=(x,z,r)=>P.freeCircle(x,z,r,l.placements,[],bounds);
for(const road of roads){
 for(let t=-29;t<=29;t+=.25){
  for(const off of [-3.05,3.05]){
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
const invalid=structuredClone(l);invalid.placements[0].facing="invalid";assert.throws(()=>A.validate(invalid));
