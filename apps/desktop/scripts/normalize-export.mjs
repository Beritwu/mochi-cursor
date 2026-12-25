import fs from 'node:fs';
import assert from 'node:assert/strict';
// Blender export retains a default white attribute alongside the authored ink.
// glTF core shading uses COLOR_0, so select the authored attribute explicitly.
// Operate only on the named Mochi standing mesh; preserve all skin/animation bytes.
const [source,out]=process.argv.slice(2);assert.ok(source&&out&&source!==out);
const b=fs.readFileSync(source);assert.equal(b.toString('ascii',0,4),'glTF');
const len=b.readUInt32LE(12),g=JSON.parse(b.subarray(20,20+len));
const p=g.meshes.find(m=>m.name==='Standing torso continuous loft')?.primitives[0];assert.ok(p);
const a0=g.accessors[p.attributes.COLOR_0],a1=g.accessors[p.attributes.COLOR_1];assert.ok(a0&&a1&&a0.count===a1.count&&a0.type===a1.type&&a1.normalized);
const v0=g.bufferViews[a0.bufferView],start=28+len+v0.byteOffset+(a0.byteOffset||0);assert.equal(a0.componentType,5121);assert.ok(b.subarray(start,start+v0.byteLength).every(x=>x===255),'Unexpected COLOR_0: refusing to replace');
p.attributes.COLOR_0=p.attributes.COLOR_1;delete p.attributes.COLOR_1;
let json=Buffer.from(JSON.stringify(g));const pad=(4-json.length%4)%4;if(pad)json=Buffer.concat([json,Buffer.alloc(pad,32)]);
const header=Buffer.alloc(20);b.copy(header,0,0,20);header.writeUInt32LE(20+json.length+b.length-(20+len),8);header.writeUInt32LE(json.length,12);
fs.writeFileSync(out,Buffer.concat([header,json,b.subarray(20+len)]));console.log('Promoted authored ink COLOR_1 to standard COLOR_0; animation/geometry bytes untouched.');
