import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const input=path.join(root,'public','models','mochi.glb');
const b=fs.readFileSync(input);
assert.equal(b.toString('ascii',0,4),'glTF');assert.equal(b.readUInt32LE(4),2);assert.equal(b.readUInt32LE(8),b.length);
const jsonLen=b.readUInt32LE(12);assert.equal(b.toString('ascii',16,20),'JSON');
const g=JSON.parse(b.toString('utf8',20,20+jsonLen));const bin=20+jsonLen;
assert.equal(b.toString('ascii',bin+4,bin+8),'BIN\0');
const off=bin+8;
const components={SCALAR:1,VEC2:2,VEC3:3,VEC4:4,MAT4:16};
function sample(i){
 const a=g.accessors[i],v=g.bufferViews[a.bufferView],c=components[a.type];
 if(!a||!v||!c||a.componentType!==5126||a.sparse)throw Error('Unsupported animation accessor');
 const start=off+(v.byteOffset||0)+(a.byteOffset||0),stride=v.byteStride||c*4;
 const vals=[];for(let n=0;n<a.count;n++){const row=[];for(let j=0;j<c;j++){const x=b.readFloatLE(start+n*stride+j*4);assert.ok(Number.isFinite(x));row.push(x)}vals.push(row)}return vals;
}
const known=['idle','walk','run','sit','load','lie','sleep','wake','left','right','both','fall','purr','stretch','meow','roll'];
const names=new Set(),clips=[],poses=new Map();
for(const a of g.animations||[]){
 assert.ok(known.includes(a.name),'Unexpected animation: '+a.name);assert.ok(!names.has(a.name),'Duplicate animation '+a.name);names.add(a.name);
 let changed=0, channels=0;const pose=new Map();
 for(const chan of a.channels){
  const sm=a.samplers[chan.sampler],times=sample(sm.input).flat(),vals=sample(sm.output);assert.ok(times.length>0);
  for(let j=1;j<times.length;j++)assert.ok(times[j]>times[j-1],'Nonincreasing keyframes');
  if(vals.length>1&&vals.some(row=>row.some((x,j)=>Math.abs(x-vals[0][j])>1e-5)))changed++;
  pose.set(chan.target.node+'/'+chan.target.path,vals[0]);channels++;
 }
 assert.ok(changed>0||['lie','sit'].includes(a.name),'Unexpected static animation: '+a.name);poses.set(a.name,pose);clips.push({name:a.name,channels,changingChannels:changed,kind:changed?'animated':'held-pose'});
}
assert.ok(names.has('idle'),'Idle is required'); if(poses.has('lie')&&clips.find(c=>c.name==='lie').kind==='held-pose'){const idle=poses.get('idle'),lie=poses.get('lie');assert.ok([...lie].some(([key,vals])=>idle.has(key)&&vals.some((v,j)=>Math.abs(v-idle.get(key)[j])>1e-4)),'Lie is not a distinct pose');}
assert.ok((g.skins||[]).some(s=>s.joints.length>=4),'No usable skin');
const triangles=(g.meshes||[]).flatMap(m=>m.primitives).reduce((sum,p)=>sum+(p.mode===undefined||p.mode===4?Math.floor(g.accessors[p.indices??p.attributes.POSITION].count/3):0),0);
const stand=g.meshes.find(m=>m.name==='Standing torso continuous loft')?.primitives[0];if(stand){const a=g.accessors[stand.attributes.COLOR_0],v=g.bufferViews[a.bufferView],begin=off+(v.byteOffset||0)+(a.byteOffset||0),bytes=b.subarray(begin,begin+v.byteLength);assert.ok(a.normalized&&[5121,5123].includes(a.componentType)&&bytes.some(x=>x<224),'Standing ink export lost authored color');} const report={bytes:b.length,triangles,meshes:g.meshes.length,joints:(g.skins||[]).map(s=>s.joints.length),clips,missing:known.filter(n=>!names.has(n))};
console.log(JSON.stringify(report,null,2));
