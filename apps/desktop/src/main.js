import './style.css';
import {listen,emit} from '@tauri-apps/api/event';
import {isTauri} from '@tauri-apps/api/core';
import {LayeredPet} from './layered-rig.js';
const canvas=document.querySelector('#fallback'),ctx=canvas.getContext('2d');
const stage=document.querySelector('#stage');stage.hidden=true;
const native=isTauri(),q=new URLSearchParams(location.search),fixed=!native&&q.has('action');
const actions=['idle','walk','run','sit','load','lie','sleep','wake','left','right','both','fall','purr','stretch','meow','roll'];
const base=import.meta.env.BASE_URL,packs=new Map(),images=new Map();
let state={action:'idle',direction:6,phase:0,frame:'blink-0',mirror:false,mode:'rig2d',coat:'black',visible:true,hat:'none',neck:'none'};
if(fixed){state={...state,action:actions.includes(q.get('action'))?q.get('action'):'idle',direction:Math.max(0,Math.min(7,Number(q.get('dir'))||0)),phase:Math.max(0,Math.min(.9999,Number(q.get('phase'))||0)),hat:['a','b'].includes(q.get('hat'))?q.get('hat'):'none',neck:['a','b'].includes(q.get('neck'))?q.get('neck'):'none',mode:q.get('mode')==='2d'?'2d':'rig2d'};if(['sleep','lie','fall','roll'].includes(state.action))state.frame=state.action;}
let rig=null,receipt=false,dirty=true,lastSprite='',spriteTicket=0,oldKey='',source='loading';
async function pack(id){if(!['black','orange'].includes(id))id='black';if(!packs.has(id))packs.set(id,fetch(base+'packs/'+id+'/manifest.json').then(r=>{if(!r.ok)throw Error('sprite pack unavailable');return r.json();}));return packs.get(id);}
async function drawSprite(s){
 const token=s.coat+'/'+s.frame+'/'+s.mirror;if(token===lastSprite)return;
 lastSprite=token;const ticket=++spriteTicket;
 try{const p=await pack(s.coat),path=p.frames[s.frame]||p.frames['idle']||p.frames['blink-0'];
 if(!path||!/^([a-z0-9_-]+\/)*[a-z0-9_-]+\.png$/i.test(path))throw Error('invalid frame');
 const url=base+'packs/'+p.id+'/'+path;
 if(!images.has(url))images.set(url,new Promise((r,j)=>{const im=new Image();im.onload=()=>r(im);im.onerror=j;im.src=url;}));
 const im=await images.get(url);if(ticket!==spriteTicket)return;ctx.setTransform(1,0,0,1,0,0);ctx.clearRect(0,0,canvas.width,canvas.height);ctx.save();if(s.mirror){ctx.translate(canvas.width,0);ctx.scale(-1,1);}ctx.drawImage(im,0,0,canvas.width,canvas.height);ctx.restore();
 }catch{if(ticket===spriteTicket)lastSprite='';}
}
function useFrame(s){
 state={...state,...s};canvas.hidden=state.visible===false;
 const key=[state.action,state.direction,state.phase,state.frame,state.mirror,state.mode,state.coat,state.hat,state.neck,state.visible].join('|');
 if(oldKey!==key){oldKey=key;dirty=true;}
}
function paint(){
 if(!dirty||!state.visible)return;dirty=false;
 let result=null;
 if(rig&&state.mode==='rig2d'&&state.coat==='black'){try{result=rig.draw(state);}catch(e){console.error('Layered asset error',e);}}
 if(result){++spriteTicket;lastSprite='';source=result.source;
  for(const [k,v] of Object.entries(result))canvas.dataset[k]=Array.isArray(v)?JSON.stringify(v):String(v);
  canvas.dataset.renderer=source;canvas.dataset.rendered='true';
  if(!receipt){let n=0;const a=ctx.getImageData(0,0,canvas.width,canvas.height).data;for(let i=3;i<a.length;i+=4)if(a[i]>32)n++;if(n>100){receipt=true;canvas.dataset.paintedPixels=String(n);if(native)void emit('pet-ready',{renderer:'openbone',paintedPixels:n,view:result.view,slots:result.slots});}}
 }else{
  if(source!=='sprite'){lastSprite='';source='sprite';}
  canvas.dataset.renderer='sprite';canvas.dataset.requested=state.action;canvas.dataset.clip=state.frame;canvas.dataset.hat='none';canvas.dataset.neck='none';canvas.dataset.rendered='false';
  void drawSprite(state);
 }
}
let prev=performance.now(),start=prev;
function loop(now){requestAnimationFrame(loop);const interval=state.action==='sleep'?100:state.action==='idle'?62:32;if(now-prev<interval)return;prev=now;if(!native&&!fixed){state.phase=((now-start)%1300)/1300;dirty=true;}paint();}
useFrame(state);paint();requestAnimationFrame(loop);
LayeredPet.load(canvas,base).then(p=>{rig=p;dirty=true;paint();}).catch(e=>{console.warn('Layered pack unavailable; original sprite fallback',e);});
if(native){listen('pet-frame',e=>useFrame(e.payload)).catch(console.error);}
else if(!fixed){let i=0;const preview=['idle','walk','run','left','sleep'];setInterval(()=>{i++;start=performance.now();useFrame({action:preview[i%preview.length],direction:(i+6)%8,hat:['none','a','b'][i%3],neck:['none','b','a'][i%3],phase:0});},2200);}
