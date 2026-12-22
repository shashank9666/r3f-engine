import fs from 'node:fs';
import path from 'node:path';
function walk(d){ let out=[]; for(const e of fs.readdirSync(d,{withFileTypes:true})){ const p=path.join(d,e.name); if(e.isDirectory()) out.push(...walk(p)); else if(p.endsWith('.d.ts')) out.push(p);} return out; }
const files=walk('node_modules/@react-three/drei');
const props={};
for(const f of files){ const t=fs.readFileSync(f,'utf8'); const re=/export (?:type|interface) (\w+Props?)\s*(?:extends[^{]+)?\{([\s\S]*?)\n\}/gm; let m; while((m=re.exec(t))){ const raw=m[1]; const name=raw.replace(/Props$/,''); const body=m[2]; const fields=[]; for(const line of body.split('\n')){ const lm=line.match(/^\s*(?:\/\*\*.*\*\/\s*)?(\w+)\??:\s*([^;]+)/); if(!lm) continue; const n=lm[1]; if(['ref','children','args','attach','key'].includes(n)) continue; const type=lm[2].trim().replace(/\s+/g,' ').slice(0,80); let kind='string'; if(/\bboolean\b/.test(type)) kind='boolean'; else if(/\bnumber\b/.test(type)) kind='number'; else if(/color|ColorRepresentation/i.test(n+type)) kind='color'; else if(/\[[^\]]+\]/.test(type) && /number/.test(type)) kind='vec3'; else if(/'.*'\s*\|/.test(type) || /\".*\"\s*\|/.test(type)) kind='select'; const options = kind==='select' ? Array.from(type.matchAll(/'([^']+)'|"([^"]+)"/g)).map(x=>x[1]||x[2]).slice(0,12) : undefined; fields.push({name:n,type,kind,...(options&&options.length?{options}:{})}); }
 if(fields.length) { props[name]=fields.slice(0,60); } }
}
fs.mkdirSync('src/drei-lab',{recursive:true});
fs.writeFileSync('src/drei-lab/prop-schemas.json', JSON.stringify(props,null,2));
console.log(Object.keys(props).length, 'schemas');