(function(root){
"use strict";
const clamp=(v,a,b)=>Math.max(a,Math.min(b,v));
const DT=1/120;
function fixed(){let acc=0;return {advance(seconds,fn){acc+=clamp(seconds,0,.1);let n=0;while(acc+1e-10>=DT&&n<12){fn(DT);acc-=DT;n++}return n},reset(){acc=0}}}
function approach(v,target,delta){return v<target?Math.min(target,v+delta):Math.max(target,v-delta)}
function circleRect(x,z,r,b){const dx=x-clamp(x,b.x-b.w/2,b.x+b.w/2),dz=z-clamp(z,b.z-b.d/2,b.z+b.d/2);return dx*dx+dz*dz<r*r}
function freeCircle(x,z,r,rects,circles,bounds){if(x-r<bounds[0]||x+r>bounds[1]||z-r<bounds[2]||z+r>bounds[3])return false;return !rects.some(b=>circleRect(x,z,r,b))&&!circles.some(b=>Math.hypot(x-b.x,z-b.z)<r+b.r)}
function slide(p,dx,dz,free){let hitX=false,hitZ=false;if(free(p.x+dx,p.z))p.x+=dx;else hitX=true;if(free(p.x,p.z+dz))p.z+=dz;else hitZ=true;return {hitX,hitZ}}
function carFree(x,z,heading,free){for(const offset of [-1.2,0,1.2])if(!free(x+Math.sin(heading)*offset,z+Math.cos(heading)*offset,.92))return false;return true}
function carStep(v,input,dt,free){const prev=v.speed;const opposite=input.throttle&&Math.sign(v.speed)!==Math.sign(input.throttle)&&Math.abs(v.speed)>.25;
let acceleration=0;if(opposite)acceleration=-Math.sign(v.speed)*7.5;else if(input.throttle>0)acceleration=3.8*(1-Math.max(0,v.speed)/25);else if(input.throttle<0)acceleration=-2.5*(1-Math.max(0,-v.speed)/6);
const rolling=.48+.018*v.speed*v.speed;v.speed+=acceleration*dt;v.speed=approach(v.speed,0,rolling*dt);if(input.brake)v.speed=approach(v.speed,0,10*dt);
if(opposite&&Math.sign(prev)!==Math.sign(v.speed))v.speed=0;v.speed=clamp(v.speed,-5.5,24);
const steerLimit=.57/(1+Math.abs(v.speed)*.045);v.steer=approach(v.steer,input.steer*steerLimit,dt*2.8);const yaw=v.speed/2.62*Math.tan(v.steer)*dt,heading=v.heading+yaw;
const x=v.x+Math.sin(v.heading+yaw/2)*v.speed*dt,z=v.z+Math.cos(v.heading+yaw/2)*v.speed*dt;
let impact=0;if(carFree(x,z,heading,free)){v.x=x;v.z=z;v.heading=heading}else{impact=Math.abs(v.speed);v.speed=0;v.steer*=.65}return {impact,accel:(v.speed-prev)/dt}}
function verticalStep(v,dt,jump,ground=0){if(jump&&v.y<=ground+.001&&v.vy<=0)v.vy=3.45;v.vy-=9.81*dt;v.y+=v.vy*dt;if(v.y<ground){v.y=ground;v.vy=0}return v}
function impulse(body,dx,dz,strength){const l=Math.hypot(dx,dz);if(l>.001){const s=Math.min(6,strength/Math.max(1,body.mass));body.vx+=dx/l*s;body.vz+=dz/l*s}}
function propStep(b,dt,free){const hit=slide(b,b.vx*dt,b.vz*dt,free);if(hit.hitX)b.vx*=-.22;if(hit.hitZ)b.vz*=-.22;const f=Math.exp(-dt*3.8);b.vx*=f;b.vz*=f;if(Math.hypot(b.vx,b.vz)<.025){b.vx=0;b.vz=0}}
root.NovaPhysics={DT,fixed,approach,circleRect,freeCircle,slide,carFree,carStep,verticalStep,impulse,propStep};
})(globalThis);