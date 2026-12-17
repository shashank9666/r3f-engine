import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { REVISION, PlaneGeometry, MeshBasicMaterial } from 'three';
import { compileShader, ShaderMaterialMaster, Vec3, Mul, Add, Sin, Time } from 'shader-composer';
import { compileModules } from 'material-composer';
import { InstancedParticles } from 'vfx-composer';
const root = new URL('./',import.meta.url);
const manifest = JSON.parse(await readFile(new URL('package.json',root),'utf8'));
for (const [name, version] of Object.entries(manifest.dependencies)) {
 const installed = JSON.parse(await readFile(new URL('node_modules/'+name+'/package.json',root),'utf8'));
 assert.equal(installed.version,version,name);
}
assert.equal(REVISION,'144','legacy Three.js');
const [shade] = compileShader(ShaderMaterialMaster({
 color: Mul(Vec3([1,.18,.045]), Add(.6,Mul(.35,Sin(Time())))),
}));
assert.match(shade.fragmentShader,/sin\(/);
const [layer] = compileShader(compileModules([state=>({...state,roughness:.37})]));
assert.ok(layer.vertexShader && layer.fragmentShader);
const geom=new PlaneGeometry(1,1), mat=new MeshBasicMaterial();
const particles=new InstancedParticles(geom,mat,16,4);
particles.emit(1,({ position })=>position.set(0,1,0));
particles.onBeforeRender();
assert.equal(particles.count,1);
assert.equal(particles.instanceMatrix.updateRange.count,16);
geom.dispose();mat.dispose();
console.log('Verified '+Object.keys(manifest.dependencies).length+' pinned packages; shader compilation, material graph and VFX buffer update passed.');
