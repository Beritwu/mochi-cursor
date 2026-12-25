import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {validatePack,buildDocument} from '../src/layered-rig.js';
const app=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const root=path.join(app,'public','rigs','mochi');
const out=path.resolve(process.argv[2]??path.join(app,'../../art/2d/openbone'));
const pack=validatePack(JSON.parse(fs.readFileSync(path.join(root,'art_pack.json'),'utf8')));
fs.mkdirSync(out,{recursive:true});
for(const [name,v] of Object.entries(pack.views)){
 const doc=buildDocument(v,name);
 for(const im of doc.images)im.src='data:image/png;base64,'+fs.readFileSync(path.join(root,im.src)).toString('base64');
 fs.writeFileSync(path.join(out,name+'.obone'),JSON.stringify(doc,null,2));
}
console.log('Exported editable OpenBone JSON documents for '+Object.keys(pack.views).join(', '));
