(function(root){
"use strict";
const palettes={coastal:{wall:0xc6b4a0,trim:0xe1d6c3,base:0x8b8475,metal:0x4e5552,glass:0x9cbdc7,accent:0x9c7060,wood:0x866a55},modern:{wall:0xb7b6ab,trim:0xd3d3cc,base:0x666d70,metal:0x333d42,glass:0x90b5c4,accent:0x52676d,wood:0x7f6b58},deco:{wall:0xd2c3aa,trim:0xece1ce,base:0x958577,metal:0x5c655d,glass:0x9db8bf,accent:0x668c86,wood:0x966b4e}};
const directions={north:[0,-1,0],south:[0,1,Math.PI],east:[1,0,-Math.PI/2],west:[-1,0,Math.PI/2]};
function facing(p){const key=p.facing??"north";if(!Object.hasOwn(directions,key))throw Error("facing");return directions[key]}
function validate(l){if(!l||l.version!==1||l.units!=="m"||l.up!=="Y"||!Array.isArray(l.placements)||!Array.isArray(l.bounds)||l.bounds.length!==4||!l.bounds.every(Number.isFinite))throw Error("layout");const ids=new Set();for(const p of l.placements){if(typeof p.id!=="string"||ids.has(p.id)||!Object.hasOwn(palettes,p.family)||![p.x,p.z,p.w,p.d,p.h,p.entry?.x,p.entry?.z,p.floors].every(Number.isFinite)||p.w!==10||p.d!==10||p.h<6||p.h>12||!Number.isInteger(p.floors)||p.floors<2||p.floors>3)throw Error("placement");ids.add(p.id);if(p.x-5<l.bounds[0]||p.x+5>l.bounds[1]||p.z-5<l.bounds[2]||p.z+5>l.bounds[3])throw Error("bounds");const [dx,dz]=facing(p);if(Math.abs(p.entry.x-(p.x+dx*5.8))>.1||Math.abs(p.entry.z-(p.z+dz*5.8))>.1)throw Error("entry");for(const q of l.placements)if(p!==q&&Math.abs(p.x-q.x)<11.8&&Math.abs(p.z-q.z)<11.8)throw Error("separation")}return l}
function plan(p){const parts=[],add=(tag,mat,x,y,z,w,h,d)=>{if(![x,y,z,w,h,d].every(Number.isFinite)||Math.min(w,h,d)<=0)throw Error("part");parts.push({tag,mat,x,y,z,w,h,d})};const H=p.h,F=-5,L=3.1,U=(H-L)/(p.floors-1);
add("foundation","base",0,0,0,10,.17,10);add("rear","wall",0,.17,4.84,10,H-.17,.32);for(const k of [-1,1])add("side","wall",k*4.84,.17,0,.32,H-.17,9.36);add("slab","trim",0,L-.14,0,10,.14,10);add("roof","trim",0,H-.14,0,10,.14,10);
for(const x of [-4.68,-2,2,4.68])add("pier","wall",x,.17,F+.2,Math.abs(x)>4?.48:.34,L-.17,.4);add("lintel","trim",0,2.66,F+.18,10,.44,.45);
for(const x of [-3.33,3.33]){add("plinth","base",x,.17,F+.2,2.15,.22,.32);add("shop-glass","glass",x,.39,F+.13,2.15,2.18,.035);for(const k of [-1,0,1])add("mullion","metal",x+k*1.075,.36,F+.09,.055,2.25,.075);add("sill","trim",x,.35,F+.08,2.15,.065,.15);add("display-deck","wood",x,.18,F+1.1,2.15,.35,1.35);add("display-backdrop","wall",x,.17,F+2.2,2.2,2.5,.12);if(p.family==="modern"){for(const k of [-1,1]){add("display-stand","trim",x+k*.65,.53,F+1.25,.4,.72,.45);add("display-item","accent",x+k*.65,1.25,F+1.25,.22,.29,.19)}}else{add("display-seat","accent",x,.52,F+1.15,1.55,.52,.65);add("seat-back","wood",x,1.04,F+1.44,1.55,.46,.12)}add("display-light","emissive",x,2.53,F+1.1,1.4,.035,.26)}
add("lobby-floor","trim",0,.17,F+1.3,3.6,.08,2.6);add("lobby-backdrop","wall",0,.25,F+2.45,3.6,2.32,.12);for(const k of [-1,1]){add("lobby-wall","wall",k*1.78,.25,F+1.3,.12,2.32,2.4);add("entry-post","metal",k*.82,.25,F+.72,.075,2.3,.13);add("door-glass","glass",k*.394,.25,F+.76,.79,2.27,.04);add("handle","metal",k*.08,1.13,F+.69,.045,.32,.055)}add("entry-header","metal",0,2.53,F+.72,1.73,.08,.12);add("lobby-light","emissive",0,2.55,F+1.4,1.3,.05,.2);
for(let f=0;f<p.floors-1;f++){const y=L+f*U;add("spandrel","wall",0,y,F+.16,10,.62,.32);add("header","wall",0,y+U-.52,F+.16,10,.52,.32);const xs=p.family==="modern"?[-3.65,-1.25,1.25,3.65]:[-3.35,0,3.35],w=p.family==="modern"?2.16:2;let edge=-5;for(const x of xs){const a=x-w/2,b=x+w/2;if(a>edge)add("upper-pier","wall",(edge+a)/2,y+.62,F+.16,a-edge,U-1.14,.32);edge=b;add("recess","base",x,y+.62,F+.67,w,U-1.14,.11);add("upper-glass","glass",x,y+.64,F+.30,w-.12,U-1.18,.035);for(const k of [-1,0,1])add("window-frame","metal",x+k*w/2,y+.58,F+.07,.06,U-1.05,.12);add("sill","trim",x,y+.58,F+.055,w+.18,.08,.14);if(p.family==="coastal"){add("balcony","trim",x,y+.19,F-.36,w+.46,.12,.68);add("rail","metal",x,y+.99,F-.69,w+.4,.045,.045);for(let j=0;j<6;j++)add("baluster","metal",x-w/2+j*w/5,y+.31,F-.69,.033,.68,.033)}if(p.family==="deco")add("fin","trim",x-w/2-.12,y,F+.02,.11,U,.27)}if(edge<5)add("upper-pier","wall",(edge+5)/2,y+.62,F+.16,5-edge,U-1.14,.32);add("course","trim",0,y-.06,F+.06,10.04,.12,.25)}
for(const k of [-1,1])for(let f=0;f<p.floors-1;f++)for(const z of [-2.8,0,2.8]){const y=L+f*U+.85;add("side-window","base",k*5.02,y,z,.045,1.35,1.45);add("side-sill","trim",k*5.08,y-.08,z,.16,.08,1.62)}
if(p.family==="deco"){for(const x of [-4.73,4.73])add("pilaster","accent",x,.17,F+.02,.48,H-.17,.45);add("crown","accent",0,H,F+.6,6.4,.38,1);add("crown","trim",0,H+.38,F+.75,4.1,.22,.72);add("canopy","accent",0,2.55,F-.25,4.2,.11,.49)}if(p.family==="modern"){add("roof-screen","metal",0,H,0,6,.68,5);add("canopy","metal",0,2.58,F-.3,4.3,.12,.6)}if(p.family==="coastal"){for(const k of [-1,1]){add("parapet","trim",0,H,k*4.88,10,.28,.23);add("parapet","trim",k*4.88,H,0,.23,.28,10)}for(const x of [-3.9,3.9]){add("ac","base",x,H+.02,1,1.1,.52,.67);for(let j=0;j<6;j++)add("vent","metal",x-.4+j*.16,H+.12,1.35,.025,.3,.025)}}return {parts,palette:palettes[p.family]}}
function build(T,p,options){const spec=plan(p),group=new T.Group();group.position.set(p.x,0,p.z);group.rotation.y=facing(p)[2];const geo=new T.BoxGeometry(1,1,1),batches=new Map();for(const o of spec.parts){if(options.partsFilter&&!options.partsFilter(o))continue;if(!batches.has(o.mat))batches.set(o.mat,[]);batches.get(o.mat).push(o)}for(const [name,items] of batches){const color=spec.palette[name]??0xffe4b6,m=options.material(name,color);if(name==="glass"){for(const o of items){const v=new T.Mesh(geo,m);v.position.set(o.x,o.y+o.h/2,o.z);v.scale.set(o.w,o.h,o.d);v.receiveShadow=true;group.add(v)}continue}const batch=new T.InstancedMesh(geo,m,items.length),d=new T.Object3D();for(let i=0;i<items.length;i++){const o=items[i];d.position.set(o.x,o.y+o.h/2,o.z);d.scale.set(o.w,o.h,o.d);d.updateMatrix();batch.setMatrixAt(i,d.matrix)}batch.instanceMatrix.needsUpdate=true;batch.computeBoundingSphere();batch.castShadow=name!=="emissive";batch.receiveShadow=true;group.add(batch)}const sign=new T.Mesh(new T.PlaneGeometry(3.7,.60),new T.MeshBasicMaterial({map:options.signTexture(p.name),side:T.DoubleSide}));sign.position.set(0,2.88,-5.065);sign.rotation.y=Math.PI;group.add(sign);const pick=new T.Mesh(new T.BoxGeometry(p.w,p.h,p.d),new T.MeshBasicMaterial({visible:false}));pick.position.y=p.h/2;group.add(pick);return {group,pick,parts:spec.parts.length}}
const IMPORTED_NAMES=["wall_window_centered_large_01","window_centered_large_01","wall_door_centered_large_01","door_centered_large_01","cornice_standard_standard_01"];
function importedPlan(p){
 if(p.family!=="coastal"||p.floors!==3||p.h!==9||p.w!==10||p.d!==10)throw Error("unsupported real facade dimensions");
 const tiles=[];for(let f=0;f<3;f++)for(let col=0;col<3;col++){const door=f===0&&col===1;tiles.push({x:-5+col*10/3,y:f*3,z:-5,names:door?[IMPORTED_NAMES[2],IMPORTED_NAMES[3]]:[IMPORTED_NAMES[0],IMPORTED_NAMES[1]],scaleX:10/9});}
 return tiles;
}
function buildImported(T,p,source,options){
 const names=new Map(IMPORTED_NAMES.map(name=>[name,source.getObjectByName(name)]));for(const [name,node] of names)if(!node)throw Error("missing GLB node "+name);
 const retained=new Set(["foundation","rear","side","slab","roof","side-window","side-sill","parapet","ac","vent"]);
 const shell=build(T,p,{...options,partsFilter:o=>retained.has(o.tag)});
 const front=new T.Group();front.name="Poly Haven facade";
 for(const tile of importedPlan(p)){const bay=new T.Group();bay.position.set(tile.x,tile.y+.001,tile.z);bay.rotation.y=Math.PI;bay.scale.x=tile.scaleX;for(const name of tile.names){const node=names.get(name).clone(true);node.position.set(0,0,0);node.rotation.set(0,0,0);node.scale.set(1,1,1);node.traverse(o=>{if(o.isMesh){o.castShadow=true;o.receiveShadow=true}});bay.add(node)}front.add(bay)}
 for(let f=1;f<=3;f++)for(let col=0;col<3;col++){const n=names.get(IMPORTED_NAMES[4]).clone(true);n.position.set(-5+col*10/3,f*3,-5.025);n.rotation.set(0,Math.PI,0);n.scale.set(10/9,1,1);n.traverse(o=>{if(o.isMesh){o.castShadow=true;o.receiveShadow=true}});front.add(n)}
 shell.group.add(front);return shell;
}

 // Shared metric road geometry. Interrupt curbs and markings at all junctions.
function streetPlan(){
 const roads=[-9.75,9.75],half=2.75,curb=.15,sidewalk=1.8,outer=half+curb+sidewalk;
 const parts=[],put=(tag,x,z,w,d)=>parts.push({tag,x,z,w,d});
 for(const vertical of [true,false]){
  const limit=vertical?36:39;
  const add=(tag,c,t,w,d)=>vertical?put(tag,c,t,w,d):put(tag,t,c,d,w);
  const spans=[[-limit,roads[0]-outer],[roads[0]+outer,roads[1]-outer],[roads[1]+outer,limit]];
  for(const c of roads){
   if(vertical)add("asphalt",c,0,half*2,limit*2);
   else for(const [lo,hi] of [[-limit,roads[0]-half],[roads[0]+half,roads[1]-half],[roads[1]+half,limit]])add("asphalt",c,(lo+hi)/2,half*2,hi-lo);
   for(const [lo,hi] of spans){
    for(const s of [-1,1]){
     add("sidewalk",c+s*(half+curb+sidewalk/2),(lo+hi)/2,sidewalk,hi-lo);
     add("curb",c+s*(half+curb/2),(lo+hi)/2,curb,hi-lo);
     add("edge",c+s*(half-.16),(lo+hi)/2,.07,hi-lo);
    }
    for(let t=lo+2;t+1<=hi-1;t+=4)add("dash",c,t,.09,1.7);
   }
   for(const cross of roads)for(const side of [-1,1])for(let i=-4;i<=4;i++)
    add("crosswalk",c+i*.55,cross+side*(half+.6),.30,.95);
  }
 }
 for(const x of roads)for(const z of roads)for(const sx of [-1,1])for(const sz of [-1,1])put("sidewalk",x+sx*(half+curb+sidewalk/2),z+sz*(half+curb+sidewalk/2),sidewalk,sidewalk);
 return {roads,half,curb,sidewalk,outer,parts};
}

root.NovaArchitecture={validate,facing,streetPlan,plan,build,importedPlan,buildImported};
})(globalThis);