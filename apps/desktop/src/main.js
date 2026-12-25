import './style.css';
import * as THREE from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { listen, emit } from '@tauri-apps/api/event';
import { isTauri } from '@tauri-apps/api/core';

const canvas=document.querySelector('#fallback');
const ctx=canvas.getContext('2d');
const stage=document.querySelector('#stage');
const packs=new Map(), images=new Map();
const actions=['idle','walk','run','sit','load','lie','sleep','wake','left','right','both','fall','purr','stretch','meow','roll'];
const form=a=>["walk","run"].includes(a)?"standing":["lie","sleep"].includes(a)?"lying":"seated";
const yaw=[-3*Math.PI/4,Math.PI,3*Math.PI/4,-Math.PI/2,Math.PI/2,-Math.PI/4,0,Math.PI/4];
const native=isTauri(), q=new URLSearchParams(location.search), fixed=!native&&q.has('action');
let state={action:'idle',direction:6,frame:'blink-0',mirror:false,phase:0,mode:'3d',coat:'black',visible:true};
if(fixed){state={...state,action:actions.includes(q.get('action'))?q.get('action'):'idle',direction:Math.max(0,Math.min(7,Number(q.get('dir'))||0)),phase:Math.max(0,Math.min(.9999,Number(q.get('phase'))||0)),mode:q.get('mode')==='2d'?'2d':'3d'}; if(['fall','roll','lie','sleep'].includes(state.action))state.frame=state.action;}
let ready=false, model=null, mixer=null, clips=new Map(), current=null, previous=null, blend=1, rendered2D='', loading2D=0;
let renderer, scene,camera, receipt=false, needsRender=true;
const base=import.meta.env.BASE_URL;
async function pack(id){
 if(!['black','orange'].includes(id))id='black';
 if(!packs.has(id))packs.set(id,fetch(base+'packs/'+id+'/manifest.json').then(r=>{if(!r.ok)throw Error('pack unavailable');return r.json()}));
 return packs.get(id);
}
async function draw2D(s){
 const token=s.coat+'/'+s.frame+'/'+s.mirror;
 if(token===rendered2D)return;
 rendered2D=token; const ticket=++loading2D;
 try{
  const p=await pack(s.coat);
  const path=p.frames[s.frame]||p.frames['idle']||p.frames['blink-0'];
  if(!path||!/^([a-z0-9_-]+\/)*[a-z0-9_-]+\.png$/i.test(path))throw Error('invalid frame');
  const url=base+'packs/'+p.id+'/'+path;
  if(!images.has(url)) images.set(url,new Promise((resolve,reject)=>{const im=new Image();im.onload=()=>resolve(im);im.onerror=reject;im.src=url;}));
  const im=await images.get(url);if(ticket!==loading2D)return;
  ctx.clearRect(0,0,384,384);ctx.save();
  if(s.mirror){ctx.translate(384,0);ctx.scale(-1,1);}
  ctx.drawImage(im,0,0,384,384);ctx.restore();
 }catch{if(ticket===loading2D)rendered2D='';}
}
function useFrame(s){
 const old=state; state={...s,visible:s.visible!==false};
 const next=clips.get(state.action);
 // Missing animations never silently masquerade as an idle 3D clip.
 const use3D=ready&&state.mode==='3d'&&state.coat==='black'&&!!next;
 stage.hidden=!use3D||!state.visible;
 canvas.hidden=use3D||!state.visible;
 stage.dataset.renderer=use3D?'glb':'sprite';
 stage.dataset.action=state.action;
 stage.dataset.direction=String(state.direction);
 stage.dataset.clipCount=String(clips.size);
 if(!state.visible)return;
 if(!use3D){void draw2D(state);if(current){mixer.stopAllAction();current=previous=null;}return;}
 if(next!==current){
  if(previous&&previous!==current)previous.stop();
  previous=current; current=next; if(previous&&form(previous.getClip().name)!==form(current.getClip().name)){previous.stop();previous=null;}
  current.reset().play(); current.paused=true;
  blend=previous&&!fixed?0:1;current.setEffectiveWeight(blend);
  if(previous){previous.paused=true;previous.setEffectiveWeight(1-blend);}
 }
 needsRender=needsRender||old.action!==state.action||old.direction!==state.direction||old.visible!==state.visible||old.phase!==state.phase;
}
function resize(){if(!renderer)return;const w=Math.max(stage.clientWidth,1),h=Math.max(stage.clientHeight,1);renderer.setSize(w,h,false);const aspect=w/h;camera.left=-1.36*aspect;camera.right=1.36*aspect;camera.updateProjectionMatrix();needsRender=true;}
function sample(dt){
 if(!current||!mixer||!model)return false;
 const phase=Number.isFinite(state.phase)?Math.max(0,Math.min(.99999,state.phase)):0;
 current.time=phase*current.getClip().duration;
 if(previous&&blend<1){blend=Math.min(1,blend+dt/.12);previous.setEffectiveWeight(1-blend);current.setEffectiveWeight(blend);if(blend>=1){previous.stop();previous=null;}}
 const target=(yaw[state.direction]??0)+(form(state.action)==="standing"?Math.PI/4:form(state.action)==="lying"?.16:0), diff=Math.atan2(Math.sin(target-model.rotation.y),Math.cos(target-model.rotation.y));
 model.rotation.y+=fixed||!receipt?diff:diff*(1-Math.exp(-12*dt));
 mixer.update(0);
 renderer.render(scene,camera);
 needsRender=Math.abs(diff)>.002||blend<1;
 stage.dataset.rendered='true';
 return true;
}
function firstReceipt(){
 if(receipt||!sample(.1))return;
 // Synchronously inspect actual framebuffer alpha after render. No screen capture or external data is read.
 const gl=renderer.getContext(),w=gl.drawingBufferWidth,h=gl.drawingBufferHeight;
 const pixels=new Uint8Array(w*h*4);gl.readPixels(0,0,w,h,gl.RGBA,gl.UNSIGNED_BYTE,pixels);
 let opaque=0;for(let i=3;i<pixels.length;i+=4)if(pixels[i]>32)opaque++;
 if(opaque<16)return;
 receipt=true;stage.dataset.paintedPixels=String(opaque);
 if(native)void emit('pet-ready',{clips:clips.size,paintedPixels:opaque});
}
try{
 renderer=new THREE.WebGLRenderer({alpha:true,antialias:true,powerPreference:'low-power',premultipliedAlpha:true});
 renderer.setPixelRatio(Math.min(window.devicePixelRatio||1,1.5));renderer.setClearColor(0,0);
 renderer.outputColorSpace=THREE.SRGBColorSpace;
 scene=new THREE.Scene();
 camera=new THREE.OrthographicCamera(-1.36,1.36,1.36,-1.36,.1,30);
 camera.position.set(0,2.05,7);camera.lookAt(0,1.02,0);
 // R05d uses painted, unlit materials; preserve them rather than relighting the cat.
 scene.add(new THREE.HemisphereLight(0xfff5e5,0x9ca9cb,1.2));
 stage.append(renderer.domElement);resize();window.addEventListener('resize',resize);
 renderer.domElement.addEventListener('webglcontextlost',e=>{e.preventDefault();ready=false;useFrame(state);});
 new GLTFLoader().load(base+'models/mochi.glb',gltf=>{
  model=new THREE.Group();
  const fit=new THREE.Group();fit.add(gltf.scene);
  model.add(fit);scene.add(model);
  const b=new THREE.Box3().setFromObject(gltf.scene),size=b.getSize(new THREE.Vector3());
  const center=b.getCenter(new THREE.Vector3());
  // Keep the orientation pivot near the body and fit the whole pose, including the tail.
  const scale=2.07/Math.max(size.y,size.x,size.z,0.001);
  fit.scale.setScalar(scale);fit.position.set(-center.x*scale,-b.min.y*scale,-center.z*scale);
  mixer=new THREE.AnimationMixer(gltf.scene);
  for(const clip of gltf.animations)if(clip.duration>0&&clip.tracks.length)clips.set(clip.name.toLowerCase(),mixer.clipAction(clip));
  ready=clips.has('idle');useFrame(state);resize();firstReceipt();
 },undefined,()=>{ready=false;useFrame(state);});
}catch{ready=false;}
let prev=performance.now(), last=prev;
function loop(now){
 requestAnimationFrame(loop);
 const interval=state.action==="sleep"?120:["idle","sit","lie"].includes(state.action)?62:32; if(now-prev<interval)return;
 const dt=Math.min((now-prev)/1000,.1);prev=now;
 if(!ready||stage.hidden||!model)return;
 // Native host supplies normalized phase; the local demo advances it only on its own.
 if(!native&&!fixed){state.phase=((now-last)%1300)/1300;needsRender=true;}
 if(needsRender||!receipt){if(receipt)sample(dt);else firstReceipt();}
}
useFrame(state);requestAnimationFrame(loop);
if(native){listen('pet-frame',event=>useFrame(event.payload)).catch(console.error);}
else if(!fixed){
 let i=0;setInterval(()=>{i=(i+1)%actions.length;last=performance.now();useFrame({...state,action:actions[i],direction:i%8,phase:0});},2600);
}
