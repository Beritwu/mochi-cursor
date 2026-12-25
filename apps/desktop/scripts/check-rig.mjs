import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import {OpenBoneInstance} from '@openbone/runtime';
import {validate} from '@openbone/core';
import {validatePack,buildDocument,DIRS,DIRECTION_MAP} from '../src/layered-rig.js';
const app=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const root=path.join(app,'public','rigs','mochi');
const pack=validatePack(JSON.parse(fs.readFileSync(path.join(root,'art_pack.json'),'utf8')));
const report=[];
for(const [key,view] of Object.entries(pack.views)){
 for(const layer of [...view.layers,...Object.values(view.outfits).flatMap(o=>o.layers)]){
  const p=path.resolve(root,layer.path);
  assert.ok(p.startsWith(root+path.sep),'Escaped asset root');
  const b=fs.readFileSync(p);assert.ok(b.subarray(0,8).equals(Buffer.from([137,80,78,71,13,10,26,10])),'PNG required');
  assert.equal(b.readUInt32BE(16),layer.width,'PNG width '+layer.path);assert.equal(b.readUInt32BE(20),layer.height,'PNG height '+layer.path);
 }
 const d=buildDocument(view,key);const issues=validate(d);
 const invalid=issues.filter(x=>x.severity==='error'||x.level==='error');
 assert.deepEqual(invalid,[],'OpenBone validation errors');
 assert.ok(d.scripts.length===0,'No arbitrary scripts in this character');
 const inst=new OpenBoneInstance(d);const anim=d.animations.some(a=>a.name==='walk')?'walk':d.animations[0].name;
 const entry=inst.animationState.setAnimation(0,anim,true,0);entry.time=.13;inst.skeleton.setSkin('outfit-a-a');inst.advance(0);
 function get(){return inst.skeleton.drawList().filter(x=>x.color[3]>.05).map(x=>({id:x.image?.id,verts:[...x.vertices]}))}
 const a=get();assert.ok(a.some(x=>x.id?.startsWith('headwear_a_')),'Missing first headwear '+key); const bOccluded=Object.values(view.outfits)[1].occludedCategories?.includes('headwear')===true;assert.ok(a.some(x=>x.id?.startsWith('neckwear_a_')),'Missing first neckwear '+key);
 inst.skeleton.setSkin('outfit-b-a');inst.advance(0);
 const b=get();assert.equal(b.some(x=>x.id?.startsWith('headwear_b_')),!bOccluded,'Second headwear visibility '+key);assert.ok(b.some(x=>x.id?.startsWith('neckwear_a_')),'First neckwear lost '+key);assert.ok(!b.some(x=>x.id?.startsWith('headwear_a_')),'Old headwear not removed');
 assert.deepEqual(a.filter(x=>x.id?.startsWith('base_')),b.filter(x=>x.id?.startsWith('base_')),'Base pose changed when swapping clothes');
 inst.skeleton.setSkin('outfit-b-b');inst.advance(0);
 const c=get();assert.equal(c.some(x=>x.id?.startsWith('headwear_b_')),!bOccluded,'Second headwear visibility after neck swap');assert.ok(c.some(x=>x.id?.startsWith('neckwear_b_')),'Second neckwear missing');assert.ok(!c.some(x=>x.id?.startsWith('neckwear_a_')),'Old neckwear not removed');
 const clips=d.animations.map(a=>({name:a.name,timelines:a.timelines.length}));const before=get();entry.time=.3;inst.advance(0);const after=get();
 const moved=before.some(x=>x.id?.startsWith('base_')&&JSON.stringify(x.verts)!==JSON.stringify(after.find(y=>y.id===x.id)?.verts));
 assert.ok(moved||key.startsWith('sleep'),'No actual bone animation in '+key);
 report.push({view:key,baseLayers:view.layers.length,bones:d.skeleton.bones.length,styles:Object.keys(view.outfits),clips,swapHeadwearAndNeckwear:true,headwearBOccluded:bOccluded,poseUnchangedOnSwap:true,moved,validationIssues:issues.length});
}
assert.equal(DIRECTION_MAP.length,8);
console.log(JSON.stringify({version:1,renderer:'OpenBone 0.5.0 Canvas2D',directions:DIRS,directionMap:DIRECTION_MAP,views:report,scope:'geometry/data only; browser render separately tested'},null,2));
