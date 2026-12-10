import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import "../../internal/web/city/architecture.js";
import "../../internal/web/city-physics.js";
const A=globalThis.NovaArchitecture,P=globalThis.NovaPhysics;
const l=A.validate(JSON.parse(await readFile(new URL("../../internal/web/city/hero-block.json",import.meta.url),"utf8")));
for(const p of l.placements){const parts=A.plan(p).parts;assert(parts.some(o=>o.tag==="shop-glass"));assert(parts.some(o=>o.tag==="lobby-backdrop"));assert(P.freeCircle(p.entry.x,p.entry.z,.32,l.placements,[],l.bounds));console.log(p.id,parts.length,"parts")}
const bad=JSON.parse(JSON.stringify(l));bad.placements[0].entry.z=18;assert.throws(()=>A.validate(bad));console.log("layout checks passed");
