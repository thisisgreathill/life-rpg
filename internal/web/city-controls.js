(function(){
const stage=document.getElementById("world-stage"),button=document.getElementById("world-fullscreen");if(!stage||!button)return;
const expanded=()=>document.fullscreenElement===stage||stage.classList.contains("world-expanded");
function update(){button.textContent=expanded()?"⛶ Exit fullscreen":"⛶ Fullscreen";requestAnimationFrame(()=>window.dispatchEvent(new Event("resize")))}
async function exit(){if(document.pointerLockElement)document.exitPointerLock?.();if(document.fullscreenElement===stage){try{await document.exitFullscreen()}catch(e){}}stage.classList.remove("world-expanded");update()}
async function toggle(){if(expanded()){await exit();return}try{if(!stage.requestFullscreen)throw Error("unavailable");await stage.requestFullscreen()}catch(e){stage.classList.add("world-expanded")}update()}
button.onclick=()=>toggle();document.addEventListener("fullscreenchange",update);
window.addEventListener("keydown",e=>{if(location.hash!=="#world3d"||/INPUT|TEXTAREA|SELECT/.test(e.target?.tagName||""))return;if(e.key.toLowerCase()==="f"&&!e.repeat){e.preventDefault();toggle()}if(e.key==="Escape"&&stage.classList.contains("world-expanded")&&!document.pointerLockElement)exit()});
window.addEventListener("hashchange",()=>{if(location.hash!=="#world3d"&&expanded())exit()});
window.cityExitFullscreen=exit;
})();