(async function(){
"use strict";
const $=id=>document.getElementById(id);let canvas=$("city-view");
if(!canvas)return;
let cleanup=()=>{};
function fallback(e){cleanup();console.warn("WebGL city unavailable",e);const replacement=canvas.cloneNode(false);canvas.replaceWith(replacement);canvas=replacement;$("world-districts").replaceChildren();$("world-assets").textContent="WebGL unavailable · switching to lightweight city";const s=document.createElement("script");s.src="/static/city3d.js";document.body.append(s)}
let T;
try{T=await import("https://cdn.jsdelivr.net/npm/three@0.170.0/build/three.module.js")}catch(e){fallback(e);return}
try{
const renderer=new T.WebGLRenderer({canvas,antialias:true,powerPreference:"low-power"});cleanup=()=>renderer.dispose();renderer.setPixelRatio(Math.min(devicePixelRatio||1,1.65));renderer.shadowMap.enabled=true;renderer.shadowMap.type=T.PCFSoftShadowMap;renderer.toneMapping=T.ACESFilmicToneMapping;renderer.toneMappingExposure=1.2;
const scene=new T.Scene();scene.background=new T.Color(0x9fbaca);scene.fog=new T.Fog(0x9fbaca,65,140);
const camera=new T.PerspectiveCamera(49,1,.1,180);const ambient=new T.HemisphereLight(0xcce7ff,0x827762,2.2);scene.add(ambient);
const sun=new T.DirectionalLight(0xffe4b6,2.8);sun.position.set(-24,48,20);sun.castShadow=true;sun.shadow.mapSize.set(1024,1024);Object.assign(sun.shadow.camera,{left:-37,right:37,top:37,bottom:-37,near:1,far:110});sun.shadow.bias=-.0005;scene.add(sun);
const materials=new Map(),geometries=new Map();function mat(c,rough=.8,metal=0){const k=c+":"+rough+":"+metal;if(!materials.has(k))materials.set(k,new T.MeshStandardMaterial({color:c,roughness:rough,metalness:metal}));return materials.get(k)}
function geom(w,h,d){const k=[w,h,d].join(":");if(!geometries.has(k))geometries.set(k,new T.BoxGeometry(w,h,d));return geometries.get(k)}
function mesh(geometry,material,parent,x,y,z,shadow=true){const o=new T.Mesh(geometry,material);o.position.set(x,y,z);o.castShadow=shadow;o.receiveShadow=true;parent.add(o);return o}
function box(parent,x,y,z,w,h,d,c,shadow=true){return mesh(geom(w,h,d),mat(c),parent,x,y+h/2,z,shadow)}
function cyl(parent,x,y,z,r,h,c,seg=12){return mesh(new T.CylinderGeometry(r,r,h,seg),mat(c),parent,x,y+h/2,z)}
function sphere(parent,x,y,z,r,c){return mesh(new T.SphereGeometry(r,12,9),mat(c),parent,x,y,z)}
const ground=box(scene,0,-.28,0,82,.28,76,0x78917e,false);
const roads=[-9,9];for(const r of roads){box(scene,r,.01,0,5,.03,72,0x414953,false);box(scene,0,.015,r,78,.035,5,0x414953,false);for(let i=-34;i<35;i+=4){box(scene,r,.055,i,.09,.015,1.7,0xd3cbb4,false);box(scene,i,.055,r,1.7,.015,.09,0xd3cbb4,false)}}
for(const x of roads)for(const z of roads){for(let i=-2;i<=2;i++){box(scene,x+i*.55,.07,z-3.1,.32,.018,1,0xe7e3d8,false);box(scene,x-3.1,.07,z+i*.55,1,.018,.32,0xe7e3d8,false)}}
const districts=[
["development","Academy",-18,-18,7,0xb8b1a2,"academy"],["jobs","Career Center",0,-18,13,0x9eabb1,"office"],["exchange","Exchange",18,-18,19,0x7f9aa7,"tower"],["gym","Wellness",-18,0,5,0xd2c0a3,"gym"],["companies","Enterprise",18,0,12,0x929b9a,"office"],["properties","Residences",-18,18,8,0xc6ad98,"home"],["mall","Shopping Mall",0,18,6,0xb7a9a1,"mall"],["people","Social Club",18,18,6,0xbba18c,"club"]
].map(([id,name,x,z,h,c,kind])=>({id,name,x,z,h,c,kind,w:10,d:10,sign:null}));
const glass=0x385b70,light=0x91b3bf,trim=0xe4ded3;
function windows(group,b){for(let y=2.1;y<b.h-.5;y+=2){for(const i of [-3.2,-1.1,1.1,3.2]){const c=(Math.round(y*10)+Math.round(i*10))%4===0?0xbcd5d5:glass;box(group,i,y,5.04,1.4,1.05,.07,c,false);box(group,i,y,-5.04,1.4,1.05,.07,c,false);box(group,5.04,y,i,.07,1.05,1.4,c,false);box(group,-5.04,y,i,.07,1.05,1.4,c,false)}box(group,0,y-.23,0,10.13,.12,10.13,trim,false)}}
function signTexture(s){const c=document.createElement("canvas");c.width=512;c.height=100;const q=c.getContext("2d");q.fillStyle="#142333";q.fillRect(0,0,512,100);q.strokeStyle="#91cbbc";q.lineWidth=4;q.strokeRect(4,4,504,92);q.fillStyle="#f2f7f7";q.font="bold 38px system-ui";q.textAlign="center";q.textBaseline="middle";q.fillText(s,256,50,476);const t=new T.CanvasTexture(c);t.colorSpace=T.SRGBColorSpace;return t}
const pickables=[];
for(const b of districts){const group=new T.Group();group.position.set(b.x,0,b.z);scene.add(group);box(group,0,0,0,13,.18,13,0xb9b9b0,false);const body=box(group,0,.18,0,10,b.h-.18,10,b.c);body.userData.district=b;pickables.push(body);windows(group,b);
box(group,0,b.h,0,10.4,.24,10.4,trim);box(group,0,b.h+.24,0,6,.7,5,0x6e7a81);
if(b.kind==="tower"){box(group,0,b.h+.94,0,2.8,2.1,2.8,glass);cyl(group,0,b.h+3.04,0,.13,2.8,0xdce2e0)}
if(b.kind==="academy"||b.kind==="home"){const roof=mesh(new T.ConeGeometry(7.3,2.1,4),mat(0x79564c),group,0,b.h+1.25,0);roof.rotation.y=Math.PI/4}
if(b.kind==="mall"||b.kind==="club"){box(group,0,2.5,5.8,7,.25,2,0x546f78);for(const x of [-3,3])cyl(group,x,.18,6.4,.13,2.35,trim)}
box(group,0,.18,5.07,2.2,2.7,.13,glass,false);box(group,0,.18,5.13,.07,2.7,.04,trim,false);box(group,0,.18,5.8,3,.15,1.4,0xd2cfc5,false);
const sign=new T.Sprite(new T.SpriteMaterial({map:signTexture(b.name),depthTest:false,depthWrite:false}));sign.position.set(0,b.h+3.6,0);sign.scale.set(7.4,1.44,1);sign.userData.district=b;group.add(sign);pickables.push(sign);b.sign=sign;
const a=document.createElement("a");a.className="district";a.href="#"+b.id;a.textContent=b.name;$("world-districts").append(a)}
// A landscaped central plaza.
box(scene,0,0,0,12,.16,12,0xc5beb0,false);for(let i=-5;i<=5;i++){box(scene,i,.17,0,.035,.01,12,0xa8a297,false);box(scene,0,.17,i,12,.01,.035,0xa8a297,false)}
cyl(scene,0,.17,0,2.4,.37,0x8f9698,32);cyl(scene,0,.54,0,2.12,.08,0x3d95b1,32);cyl(scene,0,.62,0,.5,1.2,0xc9c5b9);cyl(scene,0,1.82,0,.9,.14,0xc9c5b9);
function tree(x,z){const g=new T.Group();g.position.set(x,0,z);scene.add(g);cyl(g,0,0,0,.2,2.6,0x79634e);sphere(g,0,3,0,1.35,0x4f7952);sphere(g,.7,2.7,.2,.85,0x71965e);sphere(g,-.65,2.8,-.1,.8,0x5b8555)}
for(const x of [-30,30])for(const z of [-27,-16,-3,12,27])tree(x,z);for(const x of [-4.6,4.6])for(const z of [-4.6,4.6])tree(x,z);
for(const z of [-4,4]){box(scene,0,.48,z,2.8,.18,.6,0x7a5541);for(const x of [-1,1])box(scene,x,.15,z,.15,.33,.4,0x535b5e)}
for(const x of [-12,12])for(const z of [-25,-11,11,25]){cyl(scene,x,0,z,.075,3.6,0x48545c);box(scene,x,.0+3.6,z,.7,.16,.4,0xe7ddbd)}
function person(x,z,shirt){const root=new T.Group();root.position.set(x,0,z);scene.add(root);const skin=0xc49a7d;box(root,0,.83,0,.6,.65,.35,shirt);sphere(root,0,1.72,0,.23,skin);sphere(root,0,1.84,-.03,.205,0x352e2d);
const limbs=[];for(const side of [-1,1]){const leg=new T.Group();leg.position.set(side*.15,.83,0);root.add(leg);box(leg,0,-.7,0,.22,.7,.23,0x344052);box(leg,0,-.76,.07,.25,.13,.34,0x202831);const arm=new T.Group();arm.position.set(side*.38,1.4,0);root.add(arm);box(arm,0,-.55,0,.17,.55,.17,skin);limbs.push({leg,arm,side})}return {root,limbs}}
const player=person(0,-4,0x277e78),npcs=[];for(let i=0;i<8;i++){const z=i%2?-12:12,x=-24+i*6;npcs.push({p:person(x,z,[0x905f52,0x607d9a,0x958c62,0x625e81][i%4]),x,z,phase:i*1.4})}
function animatePerson(p,t,walking){for(const l of p.limbs){l.leg.rotation.x=walking?Math.sin(t*9)*.55*l.side:0;l.arm.rotation.x=-l.leg.rotation.x*.75} }
const traffic=[];for(let i=0;i<4;i++){const car=new T.Group();scene.add(car);box(car,0,.34,0,1.55,.55,3.1,[0x9f4241,0x768a9a,0xd1c8b3,0x354e61][i]);box(car,0,.89,-.15,1.3,.48,1.6,0x475e70);for(const x of [-.79,.79])for(const z of [-.94,.94]){const wheel=mesh(new T.CylinderGeometry(.31,.31,.21,12),mat(0x252a30),car,x,.31,z);wheel.rotation.z=Math.PI/2}traffic.push({car,i})}
let angle=.72,distance=30,active=false,raf=0,last=0,clock=0;const keys=new Set(),ray=new T.Raycaster(),pointer=new T.Vector2(),clamp=(n,a,b)=>Math.min(b,Math.max(a,n));
let cameraTarget=new T.Vector3(0,1.2,-4);
function resize(){const r=canvas.getBoundingClientRect();if(!r.width||!r.height)return;renderer.setSize(r.width,r.height,false);camera.aspect=r.width/r.height;camera.updateProjectionMatrix()}
function nearest(){let best=null;for(const b of districts){const d=Math.hypot(Math.max(0,Math.abs(player.root.position.x-b.x)-b.w/2),Math.max(0,Math.abs(player.root.position.z-b.z)-b.d/2));if(!best||d<best.d)best={b,d}}return best}
function enter(){const n=nearest();if(n.d<3.2)location.hash=n.b.id}
function valid(x,z){return Math.abs(x)<34&&Math.abs(z)<32&&!districts.some(b=>Math.abs(x-b.x)<b.w/2+.45&&Math.abs(z-b.z)<b.d/2+.45)&&Math.hypot(x,z)>2.45}
function step(dx,dz,dt){if(!dx&&!dz)return false;const l=Math.hypot(dx,dz),vx=(dx*Math.cos(angle)+dz*Math.sin(angle))/l,vz=(-dx*Math.sin(angle)+dz*Math.cos(angle))/l,p=player.root.position;const speed=keys.has("run")?7:4.2;let moved=false;if(valid(p.x+vx*dt*speed,p.z)){p.x+=vx*dt*speed;moved=true}if(valid(p.x,p.z+vz*dt*speed)){p.z+=vz*dt*speed;moved=true}if(moved)player.root.rotation.y=Math.atan2(vx,vz);return moved}
function frame(now){raf=0;if(!active)return;const dt=clamp((now-last)/1000,0,.05);last=now;clock+=dt;const walking=step(Number(keys.has("right"))-Number(keys.has("left")),Number(keys.has("down"))-Number(keys.has("up")),dt);animatePerson(player,clock,walking);
for(const n of npcs){n.p.root.position.x=n.x+Math.sin(clock*.35+n.phase)*2.6;n.p.root.rotation.y=Math.cos(clock*.35+n.phase)>0?Math.PI/2:-Math.PI/2;animatePerson(n.p,clock+n.phase,true)}
for(const t of traffic){const v=((clock*3.8+t.i*16)%62)-31;t.car.position.set(t.i%2?-8.1:8.1,0,t.i%2?v:-v);t.car.rotation.y=t.i%2?0:Math.PI}
const p=player.root.position;cameraTarget.lerp(new T.Vector3(p.x,1.2,p.z),1-Math.exp(-dt*6));camera.position.set(cameraTarget.x+Math.sin(angle)*distance,cameraTarget.y+distance*.73,cameraTarget.z+Math.cos(angle)*distance);camera.lookAt(cameraTarget);const n=nearest();$("world-place").textContent=n.d<3.2?n.b.name:"Nova City · "+(walking?"walking":"exploring");$("world-enter").disabled=n.d>=3.2;renderer.render(scene,camera);raf=requestAnimationFrame(frame)}
const map={w:"up",a:"left",s:"down",d:"right",arrowup:"up",arrowleft:"left",arrowdown:"down",arrowright:"right",shift:"run"};
window.addEventListener("keydown",e=>{if(!active||/INPUT|TEXTAREA|SELECT|BUTTON/.test(e.target?.tagName||""))return;const k=e.key.toLowerCase();if(map[k]){e.preventDefault();keys.add(map[k])}if(k==="e")enter()});
window.addEventListener("keyup",e=>keys.delete(map[e.key.toLowerCase()]));window.addEventListener("blur",()=>keys.clear());
for(const b of document.querySelectorAll("[data-walk]")){const k=b.dataset.walk;b.addEventListener("pointerdown",e=>{e.preventDefault();b.setPointerCapture(e.pointerId);keys.add(k)});for(const name of ["pointerup","pointercancel","lostpointercapture"])b.addEventListener(name,()=>keys.delete(k));b.addEventListener("click",e=>{if(e.detail===0)step(k==="left"?-1:k==="right"?1:0,k==="up"?-1:k==="down"?1:0,.2)})}
canvas.addEventListener("click",e=>{const r=canvas.getBoundingClientRect();pointer.set((e.clientX-r.left)/r.width*2-1,-(e.clientY-r.top)/r.height*2+1);ray.setFromCamera(pointer,camera);const hit=ray.intersectObjects(pickables,false)[0];if(hit?.object?.userData?.district)location.hash=hit.object.userData.district.id;else canvas.focus()});
$("world-enter").onclick=enter;$("world-rotate").onclick=()=>{angle+=Math.PI/4};$("world-zoom").onclick=()=>{distance=distance===30?16:30};$("world-reset").onclick=()=>{player.root.position.set(0,0,-4);cameraTarget.set(0,1.2,-4)};
function route(){active=location.hash==="#world3d";keys.clear();if(active){resize();last=performance.now();if(!raf)raf=requestAnimationFrame(frame)}else if(raf){cancelAnimationFrame(raf);raf=0}}
window.addEventListener("hashchange",route);window.addEventListener("resize",()=>{if(active)resize()});$("world-assets").textContent="WebGL · dynamic shadows · animated citizens · procedural models";route();
}catch(e){fallback(e)}
})();