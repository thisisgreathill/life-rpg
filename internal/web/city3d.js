(function(){
"use strict";
const $=id=>document.getElementById(id), canvas=$("city-view");
if(!canvas)return;for(const id of ["world-drive","world-module"]){const b=document.getElementById(id);if(b)b.disabled=true}const lock=document.getElementById("world-lock"),jump=document.getElementById("world-jump");if(lock){lock.disabled=true;lock.textContent="Mouse look needs WebGL"}if(jump)jump.disabled=true;const mm=document.getElementById("world-map");if(mm)mm.hidden=true;
const ctx=canvas.getContext("2d");
if(!ctx){$("world-assets").textContent="Canvas unavailable. Use the district links.";return}
const districts=[["development","Academy",-16,-16,9,"#397e90"],["jobs","Career Center",0,-16,13,"#526c99"],["exchange","Exchange",16,-16,15,"#387c72"],["gym","Wellness",-16,0,6,"#668353"],["companies","Enterprise",16,0,11,"#897454"],["properties","Residences",-16,16,9,"#846c91"],["mall","Shopping Mall",0,16,7,"#946e64"],["people","Social Club",16,16,8,"#547a91"]].map(([id,name,x,z,h,c])=>({id,name,x,z,h,c,w:9,d:9}));
for(const b of districts){const a=document.createElement("a");a.href="#"+b.id;a.className="district";a.textContent=b.name;$("world-districts").append(a)}
let angle=.6,zoom=1,W=800,H=500,active=false,raf=0,last=0,faces=[],labels=[],mesh=null;
const player={x:0,z:0},keys=new Set(),clamp=(n,a,b)=>Math.min(b,Math.max(a,n));
function resize(){const r=canvas.getBoundingClientRect();if(!r.width||!r.height)return;W=r.width;H=r.height;const d=Math.min(window.devicePixelRatio||1,2);canvas.width=Math.round(W*d);canvas.height=Math.round(H*d);ctx.setTransform(d,0,0,d,0,0)}
function project(x,y,z){const c=Math.cos(angle),s=Math.sin(angle),u=x*c-z*s,v=x*s+z*c,depth=95-v*.65-y*.55,k=Math.min(W/70,H/46)*zoom*95/depth;return {x:W/2+u*k,y:H*.57+(v*.49-y*.85)*k,d:depth}}
function color(c,k){const n=parseInt(c.slice(1),16);return "rgb("+[n>>16&255,n>>8&255,n&255].map(v=>clamp(Math.round(v*k),0,255)).join(",")+")"}
function poly(v,c){const p=v.map(a=>project(...a));faces.push({p,c,d:p.reduce((s,a)=>s+a.d,0)/p.length})}
function box(x,y,z,w,h,d,c){const a=x-w/2,b=x+w/2,f=z-d/2,g=z+d/2,t=y+h;
poly([[a,y,f],[b,y,f],[b,t,f],[a,t,f]],color(c,.72));
poly([[b,y,f],[b,y,g],[b,t,g],[b,t,f]],color(c,.88));
poly([[b,y,g],[a,y,g],[a,t,g],[b,t,g]],color(c,.96));
poly([[a,y,g],[a,y,f],[a,t,f],[a,t,g]],color(c,.65));
poly([[a,t,f],[b,t,f],[b,t,g],[a,t,g]],color(c,1.2))}
function flat(x,z,w,d,c,y=.01){poly([[x-w/2,y,z-d/2],[x+w/2,y,z-d/2],[x+w/2,y,z+d/2],[x-w/2,y,z+d/2]],c)}
function flush(){faces.sort((a,b)=>b.d-a.d);for(const f of faces){ctx.beginPath();for(let i=0;i<f.p.length;i++){const p=f.p[i];if(i)ctx.lineTo(p.x,p.y);else ctx.moveTo(p.x,p.y)}ctx.closePath();ctx.fillStyle=f.c;ctx.fill()}faces=[]}
function building(b){if(mesh){for(const tri of mesh){poly(tri.map(v=>[b.x+(v[0]-.5)*b.w,v[1]*b.h,b.z+(v[2]-.5)*b.d]),color(b.c,.7+Math.max(...tri.map(v=>v[1]))*.4))}}else{box(b.x,0,b.z,b.w,b.h,b.d,b.c);box(b.x,b.h,b.z,6,.4,6,"#263a4b")}
for(let y=1.5;y<b.h-.5;y+=2){for(let i=-1;i<=1;i++){const x=b.x+i*2,z=b.z+i*2;for(const s of [-1,1]){const f=b.z+s*4.52,g=b.x+s*4.52;poly([[x-.55,y,f],[x+.55,y,f],[x+.55,y+.7,f],[x-.55,y+.7,f]],"#9ed5d0");poly([[g,y,z-.55],[g,y,z+.55],[g,y+.7,z+.55],[g,y+.7,z-.55]],"#9bb7cf")}}}}
function nearest(){let best=null;for(const b of districts){const d=Math.hypot(Math.max(0,Math.abs(player.x-b.x)-b.w/2),Math.max(0,Math.abs(player.z-b.z)-b.d/2));if(!best||d<best.d)best={b,d}}return best}
function enter(){const n=nearest();if(n.d<3.3)location.hash=n.b.id}
function valid(x,z){return Math.abs(x)<27&&Math.abs(z)<27&&!districts.some(b=>Math.abs(x-b.x)<b.w/2+.6&&Math.abs(z-b.z)<b.d/2+.6)}
function move(x,z){if(valid(player.x+x,player.z))player.x+=x;if(valid(player.x,player.z+z))player.z+=z}
function step(dx,dz,dt){const n=Math.hypot(dx,dz);if(n)move((dx*Math.cos(angle)+dz*Math.sin(angle))*dt*9/n,(-dx*Math.sin(angle)+dz*Math.cos(angle))*dt*9/n)}
function frame(now){raf=0;if(!active)return;const dt=Math.min(.05,Math.max(0,(now-last)/1000));last=now;step(Number(keys.has("right"))-Number(keys.has("left")),Number(keys.has("down"))-Number(keys.has("up")),dt);
const grad=ctx.createLinearGradient(0,0,0,H);grad.addColorStop(0,"#102235");grad.addColorStop(1,"#244a53");ctx.fillStyle=grad;ctx.fillRect(0,0,W,H);
flat(0,0,56,56,"#415e5a",0);for(const x of [-8,8])flat(x,0,5,54,"#283a49",.02);for(const z of [-8,8])flat(0,z,54,5,"#283a49",.03);flat(0,0,10,10,"#466b70",.04);for(let i=-24;i<26;i+=4){flat(i,-8,1.5,.14,"#d3c097",.05);flat(i,8,1.5,.14,"#d3c097",.05)}flush();
for(const b of districts)building(b);for(const x of [-25,25])for(const z of [-22,-4,4,22]){box(x,0,z,.4,2,.4,"#88715a");box(x,1.7,z,2,2,2,"#397e60")}
box(player.x,0,player.z,.9,.8,.65,"#263a50");box(player.x,.8,player.z,1,1,.7,"#38d9b0");box(player.x,1.8,player.z,.65,.65,.65,"#e4b995");flush();
labels=[];ctx.font="600 12px system-ui";ctx.textAlign="center";for(const b of districts){const p=project(b.x,b.h+1.4,b.z),w=ctx.measureText(b.name).width+16;ctx.fillStyle="#101b2de8";ctx.fillRect(p.x-w/2,p.y-14,w,24);ctx.fillStyle="#e4f5ff";ctx.fillText(b.name,p.x,p.y+2);labels.push({b,x:p.x-w/2,y:p.y-14,w,h:24})}
const p=project(player.x,2.8,player.z);ctx.fillStyle="#88ffe1";ctx.beginPath();ctx.arc(p.x,p.y,4,0,Math.PI*2);ctx.fill();const n=nearest();$("world-place").textContent=n.d<3.3?n.b.name:"Nova City · walking";$("world-enter").disabled=n.d>=3.3;raf=requestAnimationFrame(frame)}
const mapping={w:"up",a:"left",s:"down",d:"right",arrowup:"up",arrowleft:"left",arrowdown:"down",arrowright:"right"};
window.addEventListener("keydown",e=>{if(!active||/INPUT|SELECT|TEXTAREA|BUTTON/.test(e.target?.tagName||""))return;const k=e.key.toLowerCase();if(mapping[k]){e.preventDefault();keys.add(mapping[k])}if(k==="e")enter()});
window.addEventListener("keyup",e=>{keys.delete(mapping[e.key.toLowerCase()])});window.addEventListener("blur",()=>keys.clear());
for(const b of document.querySelectorAll("[data-walk]")){const k=b.dataset.walk;b.addEventListener("pointerdown",e=>{e.preventDefault();b.setPointerCapture(e.pointerId);keys.add(k)});for(const event of ["pointerup","pointercancel","lostpointercapture"])b.addEventListener(event,()=>keys.delete(k));b.addEventListener("click",e=>{if(e.detail===0)step(k==="left"?-1:k==="right"?1:0,k==="up"?-1:k==="down"?1:0,.15)})}
canvas.addEventListener("click",e=>{const r=canvas.getBoundingClientRect(),x=e.clientX-r.left,y=e.clientY-r.top;const hit=labels.find(l=>x>=l.x&&x<=l.x+l.w&&y>=l.y&&y<=l.y+l.h);if(hit)location.hash=hit.b.id;else canvas.focus()});
$("world-enter").onclick=enter;$("world-rotate").onclick=()=>{angle+=Math.PI/4};$("world-zoom").onclick=()=>{zoom=zoom===1?1.2:1};$("world-reset").onclick=()=>{player.x=0;player.z=0};
function route(){active=location.hash==="#world3d";keys.clear();if(active){resize();last=performance.now();if(!raf)raf=requestAnimationFrame(frame)}else if(raf){cancelAnimationFrame(raf);raf=0}}
window.addEventListener("hashchange",route);window.addEventListener("resize",()=>{if(active)resize()});
fetch("/static/city-meshes.json").then(r=>{if(!r.ok)throw Error("asset");return r.json()}).then(data=>{const t=data.tower;const validMesh=Array.isArray(t)&&t.length>0&&t.length<2000&&t.every(tr=>Array.isArray(tr)&&tr.length===3&&tr.every(v=>Array.isArray(v)&&v.length===3&&v.every(n=>Number.isFinite(n)&&n>=0&&n<=1)));if(data.source==="sculta-3d@0.4.6"&&validMesh){mesh=t;$("world-assets").textContent="Sculta-generated geometry · local 3D renderer"}else{$("world-assets").textContent="Procedural geometry · Sculta generation not run"}}).catch(()=>{$("world-assets").textContent="Procedural geometry · asset manifest unavailable"});
route();
})();