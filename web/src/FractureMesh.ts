import { BufferGeometry, Float32BufferAttribute, Vector3 } from "three";
import type { SceneObject } from "./scene";

type Fracture = NonNullable<SceneObject["fracture_mesh"]>;

/** Match the native closed convex solid checks before rendering/adding a collider. */
export function validFractureMesh(mesh: {faces:{vertices:[number,number,number][]}[]}) {
  const points: Vector3[] = [];
  const planes: {normal:Vector3; d:number}[] = [];
  const edges = new Map<number, [number,number]>();
  const a=new Vector3(), b=new Vector3(), cross=new Vector3();
  let volume6=0;
  for (const {vertices} of mesh.faces) {
    const [origin,...rest]=vertices.map(v=>new Vector3(...v));
    const face=[origin,...rest];
    const normal=new Vector3();
    for(let i=1;i+1<face.length;i++) {
      normal.add(cross.crossVectors(a.subVectors(face[i],origin),b.subVectors(face[i+1],origin)));
      volume6+=origin.dot(cross.crossVectors(face[i],face[i+1]));
    }
    if (normal.lengthSq()===0) return false;
    normal.normalize();
    const d=normal.dot(origin);
    const ids: number[]=[];
    for(const p of face) {
      if(Math.abs(normal.dot(p)-d)>2e-5) return false;
      let id=points.findIndex(q=>Math.abs(p.x-q.x)<=2e-6 && Math.abs(p.y-q.y)<=2e-6 && Math.abs(p.z-q.z)<=2e-6);
      if(id===-1) { id=points.length;points.push(p); }
      if(ids.includes(id)) return false;
      ids.push(id);
    }
    for(let i=0;i<ids.length;i++) {
      const u=ids[i],v=ids[(i+1)%ids.length],w=ids[(i+2)%ids.length];
      if(cross.crossVectors(a.subVectors(points[v],points[u]),b.subVectors(points[w],points[v])).dot(normal)<-1e-7) return false;
      const key=Math.min(u,v)*4096+Math.max(u,v);
      const edge=edges.get(key) ?? [0,0];
      if(edge[0]===2) return false;
      edge[0]++; edge[1]+=u<v ? 1 : -1; edges.set(key,edge);
    }
    planes.push({normal,d});
  }
  return volume6>6e-6 && [...edges.values()].every(([n,dir])=>n===2 && dir===0)
    && planes.every(({normal,d})=>points.every(p=>normal.dot(p)<=d+2e-5));
}

export function fractureGeometry(mesh:Fracture, size:SceneObject["size"]) {
  const groups:[number[],number[]]=[[],[]];
  const unique=new Map<string,number[]>();
  for(const {vertices,interior} of mesh.faces) {
    const p=vertices.map(v=>v.map((n,i)=>n*size[i]));
    const output=groups[interior ? 1 : 0];
    for(const v of p) unique.set(v.join(","),v);
    for(let i=1;i+1<p.length;i++) output.push(...p[0],...p[i],...p[i+1]);
  }
  const geometry=new BufferGeometry();
  geometry.setAttribute("position",new Float32BufferAttribute([...groups[0], ...groups[1]],3));
  geometry.computeVertexNormals();
  if(groups[0].length) geometry.addGroup(0,groups[0].length/3,0);
  if(groups[1].length) geometry.addGroup(groups[0].length/3,groups[1].length/3,1);
  const hull=new Float32Array([...unique.values()].flat());
  return {geometry,hull};
}
