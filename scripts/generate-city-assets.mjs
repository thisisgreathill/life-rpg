import {exportMesh} from "sculta-3d";
import {writeFile} from "node:fs/promises";
const code='tower = box(10, 9, 12) | bevel(vertical, 0.5)';
const raw=await exportMesh(code,"obj",{strict:true});
const obj=typeof raw==="string"?raw:new TextDecoder().decode(raw);
const vertices=[],faces=[];
for(const line of obj.split(/\r?\n/)){const a=line.trim().split(/\s+/);if(a[0]==="v"){const v=a.slice(1,4).map(Number);if(v.length!==3||v.some(n=>!Number.isFinite(n)))throw Error("Invalid vertex");vertices.push(v)}else if(a[0]==="f"){const ids=a.slice(1).map(s=>{const k=Number(s.split("/")[0]);return k<0?vertices.length+k:k-1});for(let i=1;i<ids.length-1;i++)faces.push([ids[0],ids[i],ids[i+1]])}}
if(!vertices.length||!faces.length||faces.length>=2000)throw Error("Invalid or excessive Sculta mesh");
const min=[0,1,2].map(i=>Math.min(...vertices.map(v=>v[i]))),max=[0,1,2].map(i=>Math.max(...vertices.map(v=>v[i]))),span=max.map((v,i)=>v-min[i]);if(span.some(v=>v<=0))throw Error("Invalid bounds");
const up=span.indexOf(Math.max(...span)),horizontal=[0,1,2].filter(i=>i!==up);
const norm=v=>[horizontal[0],up,horizontal[1]].map(i=>(v[i]-min[i])/span[i]);
const triangles=faces.map(f=>f.map(i=>{if(!vertices[i])throw Error("Invalid face");return norm(vertices[i])}));
await writeFile(new URL("../internal/web/city-meshes.json",import.meta.url),JSON.stringify({source:"sculta-3d@0.4.6",tower:triangles})+"\n");
console.log("Generated",triangles.length,"triangles from Sculta");
