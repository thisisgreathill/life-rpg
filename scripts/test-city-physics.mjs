import assert from "node:assert/strict";
import "../internal/web/city-physics.js";
const P=globalThis.NovaPhysics;
let ticks=0;const f=P.fixed();for(let i=0;i<60;i++)f.advance(1/60,()=>ticks++);assert.equal(ticks,120);
const j={y:0,vy:0};let peak=0;for(let i=0;i<240;i++){P.verticalStep(j,P.DT,i===0);peak=Math.max(peak,j.y)}assert(peak>.54&&peak<.65);assert.equal(j.y,0);
const v={x:0,z:0,speed:0,steer:0,heading:0},free=(x,z,r)=>P.freeCircle(x,z,r,[{x:0,z:9,w:8,d:1}],[],[-100,100,-100,100]);for(let i=0;i<1200;i++)P.carStep(v,{throttle:1,steer:0,brake:false},P.DT,free);assert(v.z<6.4);assert.equal(v.speed,0);
const car={x:0,z:0,speed:0,steer:0,heading:0};for(let i=0;i<600;i++)P.carStep(car,{throttle:1,steer:0,brake:false},P.DT,()=>true);assert(car.speed>8&&car.speed<20);for(let i=0;i<300;i++)P.carStep(car,{throttle:0,steer:0,brake:true},P.DT,()=>true);assert.equal(car.speed,0);
const b={x:0,z:0,vx:0,vz:0,mass:8};P.impulse(b,1,0,30);for(let i=0;i<240;i++)P.propStep(b,P.DT,()=>true);assert(b.x>.5&&Math.abs(b.vx)<.03);console.log("physics tests passed");
