import {createDocument} from '@openbone/core';
import {OpenBoneInstance} from '@openbone/runtime';
import {CanvasRenderer} from '@openbone/render-canvas';

export const DIRS=['front','front-left','left','back-left','back'];
export const DIRECTION_MAP=[['back-left',false],['back',false],['back-left',true],['left',false],['left',true],['front-left',false],['front',false],['front-left',true]];
export const BASE_ACTIONS=['idle','walk','run','left','right','both','purr','load','stretch','roll','meow','wake'];
export const REST_ACTIONS=['lie','sleep'];
const SAFE=/^[a-zA-Z0-9_./-]+\.png$/;
const ID=/^[a-zA-Z0-9_-]{1,48}$/;
const number=(n)=>typeof n==='number'&&Number.isFinite(n);
const pathOk=p=>typeof p==='string'&&p.length<200&&SAFE.test(p)&&!p.startsWith('/')&&!p.split('/').some(x=>!x||x==='..'||x==='.');
const boneName=x=> x==='body'?'torso':x==='eyes'?'face':x;
const parentOf=name=>name==='torso'?'root':['face','eyelid','eyes','eye','ear-near','ear-far'].includes(name)?'head':'torso';

export function validatePack(pack){
 if(!pack||!pack.views||!DIRS.every(x=>Object.hasOwn(pack.views,x)))throw Error('Five direction views required');
 let count=0;
 const viewKeys=Object.keys(pack.views);
 if(viewKeys.length>12)throw Error('Too many view variants');
 for(const [key,v] of Object.entries(pack.views)){
  if(!ID.test(key)||!Number.isInteger(v.canvasWidth)||!Number.isInteger(v.canvasHeight)||v.canvasWidth<32||v.canvasHeight<32||v.canvasWidth>1024||v.canvasHeight>1024)throw Error('Invalid artboard: '+key);
  if(!Array.isArray(v.layers)||v.layers.length<2||v.layers.length>24)throw Error('Invalid base layers '+key);
  const styles=Object.keys(v.outfits??{});if(styles.length!==2)throw Error('Two outfits required: '+key);
  const validate=(l)=>{
   count++;if(!ID.test(l.name)||!ID.test(l.bone)||!pathOk(l.path)||!['x','y','width','height','pivotX','pivotY','drawOrder'].every(k=>number(l[k])))throw Error('Invalid registered layer in '+key);
   if(l.width<=0||l.height<=0||l.width>1024||l.height>1024||l.x<0||l.y<0||l.x+l.width>v.canvasWidth+1||l.y+l.height>v.canvasHeight+1)throw Error('Invalid crop in '+key+': '+l.name);
   if(l.pivotX<0||l.pivotX>v.canvasWidth||l.pivotY<0||l.pivotY>v.canvasHeight)throw Error('Invalid pivot: '+l.name);
  };
  v.layers.forEach(validate);if(!v.layers.some(l=>boneName(l.bone)==='torso')||!v.layers.some(l=>boneName(l.bone)==='head'))throw Error('Head or torso missing: '+key);
  for(const name of styles){if(!ID.test(name)||!Array.isArray(v.outfits[name].layers)||v.outfits[name].layers.length<1||v.outfits[name].layers.length>8)throw Error('Invalid outfit '+key);v.outfits[name].layers.forEach(validate);}
 }
 if(count>320)throw Error('Asset pack too large');
 return pack;
}

const linear=(time,value)=>({time,value,curve:'linear'});
const smooth=(time,value)=>({time,value,curve:[.33,0,.67,1]});
function timeline(id,property,values,curve=smooth){return {target:'bone',id,property,keys:values.map(([t,v])=>curve(t,v))};}
function makeAnimation(name,duration,bones,view,options={}){
 const out=[],b=(id)=>bones.find(x=>x.id===id);
 const add=(id,p,values,curve)=>{if(b(id))out.push(timeline(id,p,values,curve));};
 const seq=(v0,v1,v2)=>[[0,v0],[duration/2,v1],[duration,v2]];
 const w=view.canvasWidth,h=view.canvasHeight;
 const torso=b('torso'),side=options.side;

 if(name==='idle'||name==='load'){
  add('torso','scaleY',seq(1,1.015,1));
  add('head','rotation',seq(0,2,0));
  add('tail','rotation',[[0,-5],[duration*.35,5],[duration*.7,-3],[duration,-5]]);
 }else if(name==='purr'){
  add('torso','rotation',[[0,-5],[duration*.5,5],[duration,-5]]);
  add('torso','scaleY',seq(1,1.05,1));
  add('head','rotation',[[0,-6],[duration*.5,6],[duration,-6]]);
  add('tail','rotation',[[0,-12],[duration*.5,12],[duration,-12]]);
 }else if(name==='walk'||name==='run'){
  const isRun=name==='run';
  const amp=(isRun?19:14)*(side?1:.72);
  const rise=h*(isRun?.042:.025);
  const stepLift=h*(isRun?.032:.022);
  const pitch=isRun?5:2.8;
  const phases=[['fore-near',1],['fore-far',-1],['hind-near',-1],['hind-far',1]];
  for(const [id,d] of phases){
   const bone=b(id);
   if(!bone)continue;
   add(id,'rotation',[[0,-amp*d],[duration*.25,0],[duration*.5,amp*d],[duration*.75,0],[duration,-amp*d]],linear);
   if(d>0){
    add(id,'y',[[0,bone.y],[duration*.25,bone.y+stepLift],[duration*.5,bone.y],[duration,bone.y]]);
   }else{
    add(id,'y',[[0,bone.y],[duration*.5,bone.y],[duration*.75,bone.y+stepLift],[duration,bone.y]]);
   }
  }
  if(torso){
   add('torso','y',[[0,torso.y],[duration*.25,torso.y+rise],[duration*.5,torso.y],[duration*.75,torso.y+rise],[duration,torso.y]]);
   add('torso','rotation',seq(-pitch,pitch,-pitch));
   add('torso','scaleY',[[0,1],[duration*.25,.96],[duration*.5,1.03],[duration*.75,.96],[duration,1]]);
  }
  add('head','rotation',seq(isRun?-5.5:-3.8,isRun?5.5:3.8,isRun?-5.5:-3.8));
  add('tail','rotation',seq(isRun?-15:-10,isRun?15:10,isRun?-15:-10));
 }else if(['left','right','both'].includes(name)){
  const selected=name==='left'?['fore-near']:name==='right'?['fore-far']:['fore-near','fore-far'];
  const active=selected.filter(b);if(!active.length&&b('fore-near'))active.push('fore-near');
  for(const id of active){
   const bone=b(id);
   const rot=side?-28:(id==='fore-far'?14:-14);
   const lift=side?h*.036:h*.022;
   const dx=side?-w*.018:(id==='fore-far'?w*.012:-w*.012);
   add(id,'rotation',[[0,0],[duration*.22,rot],[duration*.55,rot*.82],[duration*.8,rot*.95],[duration,0]]);
   add(id,'y',[[0,bone.y],[duration*.25,bone.y+lift],[duration*.65,bone.y+lift*.75],[duration,bone.y]]);
   add(id,'x',[[0,bone.x],[duration*.25,bone.x+dx],[duration*.65,bone.x+dx*.7],[duration,bone.x]]);
  }
  if(torso){
   add('torso','y',seq(torso.y,torso.y+h*.032,torso.y));
   add('torso','scaleY',[[0,1],[duration*.25,1.07],[duration*.6,.96],[duration,1]]);
   add('torso','rotation',seq(0,name==='right'?-6:6,0));
  }
  add('head','rotation',seq(0,name==='right'?-9:9,0));
  add('tail','rotation',seq(0,12,0));
 }else if(name==='roll'){
  // Upright playful paw-paddling / kneading for scroll (no full-cat spinning).
  const fn=b('fore-near');
  if(fn){
   const stroke=side?-18:-12;
   add('fore-near','rotation',[[0,0],[duration*.2,stroke],[duration*.45,2],[duration*.7,stroke],[duration,0]]);
   add('fore-near','y',[[0,fn.y],[duration*.2,fn.y+h*.024],[duration*.45,fn.y],[duration*.7,fn.y+h*.022],[duration,fn.y]]);
  }
  const ff=b('fore-far');
  if(ff){
   const stroke=side?-18:12;
   add('fore-far','rotation',[[0,0],[duration*.2,2],[duration*.45,stroke],[duration*.7,2],[duration*.85,stroke],[duration,0]]);
   add('fore-far','y',[[0,ff.y],[duration*.2,ff.y],[duration*.45,ff.y+h*.024],[duration*.7,ff.y],[duration*.85,ff.y+h*.022],[duration,ff.y]]);
  }
  if(torso){
   add('torso','y',[[0,torso.y],[duration*.25,torso.y+h*.028],[duration*.5,torso.y],[duration*.75,torso.y+h*.028],[duration,torso.y]]);
   add('torso','rotation',[[0,-4.5],[duration*.25,4.5],[duration*.5,-4.5],[duration*.75,4.5],[duration,-4.5]]);
  }
  add('head','rotation',[[0,-6],[duration*.5,6],[duration,-6]]);
  add('tail','rotation',[[0,-12],[duration*.5,12],[duration,-12]]);
 }else if(name==='meow'){
  if(torso){
   add('torso','y',[[0,torso.y],[duration*.25,torso.y+h*.042],[duration*.7,torso.y+h*.02],[duration,torso.y]]);
   add('torso','scaleY',[[0,1],[duration*.25,1.07],[duration*.65,1.02],[duration,1]]);
  }
  add('head','rotation',[[0,0],[duration*.2,-12],[duration*.65,-8],[duration,0]]);
  add('tail','rotation',[[0,0],[duration*.25,20],[duration*.75,10],[duration,0]]);
 }else if(name==='stretch'){
  add('torso','scaleX',seq(1,1.1,1));
  add('torso','scaleY',seq(1,.91,1));
  add('fore-near','rotation',seq(0,-24,0));
  add('fore-far','rotation',seq(0,-24,0));
  add('tail','rotation',seq(0,18,0));
 }else if(name==='wake'){
  add('torso','scaleX',[[0,1.06],[duration*.5,.97],[duration,1]]);
  add('torso','scaleY',[[0,.93],[duration*.5,1.05],[duration,1]]);
  add('head','rotation',[[0,8],[duration*.45,-10],[duration,0]]);
  add('tail','rotation',seq(0,16,0));
 }else if(name==='sleep'||name==='lie'){
  add('torso','scaleY',seq(1,1.016,1));
  add('tail','rotation',seq(0,3,0));
 }
 if(name==='idle'&&b('eye'))add('eye','scaleY',[[0,1],[duration*.72,1],[duration*.78,.08],[duration*.84,1],[duration,1]]);
 return {id:name,name,duration,timelines:out,events:[]};
}

function classify(layer){
 const c=String(layer.category??'').toLowerCase();
 if(c==='headwear'||c==='neckwear')return c;
 return /hat|glass|head|cap|beret|helmet|bow.head/.test((layer.name+' '+layer.bone).toLowerCase())?'headwear':'neckwear';
}

export function buildDocument(view,key){
 const doc=createDocument('Mochi '+key,{width:view.canvasWidth,height:view.canvasHeight,originX:0,originY:0,background:null});
 const root=doc.skeleton.bones[0];root.id='root';
 const points=new Map([['root',{x:0,y:0}]]);
 for(const l of view.layers){const id=boneName(l.bone);if(!points.has(id))points.set(id,{x:l.pivotX,y:-l.pivotY});}
 const bones=doc.skeleton.bones;
 const buildBone=(id)=>{
  if(id==='root'||bones.some(b=>b.id===id))return;
  if(!points.has(id))return;
  let parent=parentOf(id);if(!points.has(parent))parent='root';buildBone(parent);
  const p=points.get(id),q=points.get(parent);
  bones.push({id,name:id,parent,length:12,x:p.x-q.x,y:p.y-q.y,rotation:0,scaleX:1,scaleY:1,shearX:0,shearY:0,inherit:'normal'});
 };
 for(const id of points.keys())buildBone(id);
 const attach=(l,id)=>{
  let bone=boneName(l.bone);if(!points.has(bone))bone=classify(l)==='headwear'?'head':'torso';
  const p=points.get(bone)??points.get('root');const image=id+'_image';
  doc.images.push({id:image,name:l.name,src:l.path,width:l.width,height:l.height});
  const region={type:'region',name:'main',image,x:l.x+l.width/2-p.x,y:-l.y-l.height/2-p.y,rotation:0,scaleX:1,scaleY:1,width:l.width,height:l.height,color:'#ffffff'};
  return {slot:{id,name:id,bone,color:'#ffffff',attachment:'main',blend:'normal'},region,order:l.drawOrder};
 };
 const collected=[],def=doc.skeleton.skins[0];
 view.layers.forEach((l,i)=>{const a=attach(l,'base_'+i);if(l.defaultVisible===false||l.state==='closed')a.slot.color='#ffffff00';def.attachments[a.slot.id]={main:a.region};collected.push(a);});
 const styles=Object.keys(view.outfits).sort();
 for(let j=0;j<styles.length;j++){
  const style=j===0?'a':'b',o=view.outfits[styles[j]];
  for(const category of ['headwear','neckwear']){
   const skin={id:category+'-'+style,name:category+'-'+style,attachments:{}};
   o.layers.filter(l=>classify(l)===category).forEach((l,i)=>{const a=attach(l,category+'_'+style+'_'+i);skin.attachments[a.slot.id]={main:a.region};collected.push(a);});
   doc.skeleton.skins.push(skin);
  }
 }
 doc.skeleton.slots=collected.sort((a,b)=>a.order-b.order).map(x=>x.slot);
 doc.skeleton.skinSets=[];
 for(const hat of ['none','a','b'])for(const neck of ['none','a','b']){
  if(hat==='none'&&neck==='none')continue;const id='outfit-'+hat+'-'+neck,skins=[];
  if(hat!=='none')skins.push('headwear-'+hat);
  if(neck!=='none')skins.push('neckwear-'+neck);
  doc.skeleton.skinSets.push({id,name:id,skins});
 }
 const rest=key.startsWith('sleep');
 const closed=view.layers.map((l,i)=>({l,id:'base_'+i})).filter(({l})=>l.state==='closed'||l.defaultVisible===false);
 const dur={idle:4,walk:.72,run:.44,left:.42,right:.42,both:.52,purr:1.3,load:3.2,stretch:.8,wake:.65,meow:1.1,lie:2.1,sleep:3.6,roll:.64};
 doc.animations=(rest?REST_ACTIONS:BASE_ACTIONS).map(n=>{
  const a=makeAnimation(n,dur[n],bones,view,{side:key==='left'||key.includes('-left')});
  if(n==='idle'&&closed.length){
   for(const {id} of closed)a.timelines.push({target:'slot',id,property:'color',keys:[[0,'#ffffff00'],[dur[n]*.74,'#ffffff00'],[dur[n]*.77,'#ffffffff'],[dur[n]*.83,'#ffffff00'],[dur[n],'#ffffff00']].map(([time,value])=>({time,value,curve:'stepped'}))});
  }
  if((n==='sleep'||n==='lie'||n==='purr')&&closed.length){
   for(const {id} of closed)a.timelines.push({target:'slot',id,property:'color',keys:[{time:0,value:'#ffffffff',curve:'stepped'}]});
  }
  return a;
 });
 return doc;
}

export class LayeredPet {
 constructor(canvas,pack,images){
  this.canvas=canvas;this.ctx=canvas.getContext('2d');this.pack=pack;this.images=images;this.sessions=new Map();
  this.art=document.createElement('canvas');this.artCtx=this.art.getContext('2d');
  this.stroke=document.createElement('canvas');this.strokeCtx=this.stroke.getContext('2d');this.outer=document.createElement('canvas');this.outerCtx=this.outer.getContext('2d');
 }
 static async load(canvas,base){
  const url=base+'rigs/mochi/art_pack.json';
  const response=await fetch(url);if(!response.ok)throw Error('Rig manifest unavailable');
  const raw=await response.text();if(raw.length>512000)throw Error('Rig manifest too large');
  const pack=validatePack(JSON.parse(raw)),images=new Map();
  const imagesToLoad=new Map();
  for(const v of Object.values(pack.views))for(const l of [...v.layers,...Object.values(v.outfits).flatMap(x=>x.layers)])imagesToLoad.set(l.path,l);
  await Promise.all([...imagesToLoad].map(async([path,l])=>{
   const im=new Image();im.src=base+'rigs/mochi/'+path;await im.decode();
   if(im.naturalWidth!==Math.round(l.width)||im.naturalHeight!==Math.round(l.height))throw Error('Image registration mismatch: '+path);
   images.set(path,im);
  }));
  return new LayeredPet(canvas,pack,images);
 }
 getSession(view){
  if(!this.sessions.has(view)){
   const d=buildDocument(this.pack.views[view],view),instance=new OpenBoneInstance(d);
   const map=new Map(d.images.map(x=>[x.id,this.images.get(x.src)]));
   this.sessions.set(view,{d,instance,renderer:new CanvasRenderer(this.artCtx,id=>map.get(id)),entry:null,action:null,skin:null});
  }
  return this.sessions.get(view);
 }
 draw(state){
  const dir=Number.isInteger(state.direction)?Math.max(0,Math.min(7,state.direction)):6;
  let [view,mirror]=DIRECTION_MAP[dir],requested=state.action,action=requested;
  const hat=['a','b'].includes(state.hat)?state.hat:'none',neck=['a','b'].includes(state.neck)?state.neck:'none';
  if(REST_ACTIONS.includes(action)&&this.pack.views['sleep-left']){view='sleep-left';mirror=[2,4,7].includes(dir);}
  else if(action==='sit'&&this.pack.views['sit-left']){view='sit-left';mirror=[2,4,7].includes(dir);action='idle';}
  else if(!BASE_ACTIONS.includes(action)){
   if(hat==='none'&&neck==='none')return null;
   action='idle';
  }
  const s=this.getSession(view),w=s.d.width,h=s.d.height;
  if(!s.d.animations.some(x=>x.name===action))return null;
  if(this.art.width!==w||this.art.height!==h){this.art.width=w;this.art.height=h;this.stroke.width=w;this.stroke.height=h;this.outer.width=w;this.outer.height=h;}
  const skin=hat==='none'&&neck==='none'?null:'outfit-'+hat+'-'+neck;
  if(s.skin!==skin){s.instance.skeleton.setSkin(skin);s.skin=skin;}
  if(s.action!==action){s.entry=s.instance.animationState.setAnimation(0,action,true,0);s.action=action;}
  const phase=Number.isFinite(state.phase)?Math.max(0,Math.min(.99999,state.phase)):0;
  s.entry.time=s.entry.duration*phase;s.instance.advance(0);
  s.renderer.render(s.instance.skeleton,{background:null});
  const outline=this.pack.outline??{};
  const radius=Math.min(w/30,Math.max(1,Number(outline.widthPixels??outline.width??outline.widthPx??w*.013)));
  const hex=(v,f)=>typeof v==='string'&&/^#[0-9a-f]{6}$/i.test(v)?v:f;
  const halo=(a,r,color)=>{a.setTransform(1,0,0,1,0,0);a.clearRect(0,0,w,h);a.globalCompositeOperation='source-over';
   for(let i=0;i<16;i++){const t=i*Math.PI/8;a.drawImage(this.art,Math.cos(t)*r,Math.sin(t)*r);}
   a.drawImage(this.art,0,0);a.globalCompositeOperation='source-in';a.fillStyle=color;a.fillRect(0,0,w,h);a.globalCompositeOperation='source-over';};
  halo(this.outerCtx,radius+Math.min(3,Math.max(0,Number(outline.outerWidthPixels??1))),hex(outline.outerInk,'#473b3c'));
  halo(this.strokeCtx,radius,hex(outline.ivory??outline.color,'#fff6df'));
  const ctx=this.ctx,W=this.canvas.width,H=this.canvas.height;
  const scale=Math.min(W/w,H/h)*.90,ow=w*scale,oh=h*scale;
  const oy=(H-oh)/2+H*.035;
  ctx.setTransform(1,0,0,1,0,0);ctx.clearRect(0,0,W,H);ctx.save();ctx.imageSmoothingEnabled=true;ctx.imageSmoothingQuality='high';
  if(mirror){ctx.translate(W,0);ctx.scale(-1,1);}
  ctx.drawImage(this.outer,(W-ow)/2,oy,ow,oh);ctx.drawImage(this.stroke,(W-ow)/2,oy,ow,oh);ctx.drawImage(this.art,(W-ow)/2,oy,ow,oh);ctx.restore();
  const draw=s.instance.skeleton.drawList().filter(i=>i.color[3]>.025);const occluded=[];const styles=Object.keys(this.pack.views[view].outfits).sort();if(hat!=='none'&&this.pack.views[view].outfits[styles[hat==='a'?0:1]].occludedCategories?.includes('headwear'))occluded.push('headwear');if(neck!=='none'&&this.pack.views[view].outfits[styles[neck==='a'?0:1]].occludedCategories?.includes('neckwear'))occluded.push('neckwear');
  return {view,mirror,requested,clip:action,hat,neck,occluded,slots:draw.length,skin,source:requested===action?'rig2d':'rig2d-hold',images:draw.map(i=>i.image?.id??'').filter(Boolean)};
 }
}
