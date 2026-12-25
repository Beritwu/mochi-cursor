import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const app=path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const root=path.resolve(app,'../..');
await fs.mkdir(path.join(app,'public','packs'),{recursive:true});
await fs.cp(path.join(root,'packs'),path.join(app,'public','packs'),{recursive:true,force:true});
