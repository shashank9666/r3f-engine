import { useFrame } from "@react-three/fiber";
import { useEffect, useMemo } from "react";
import { Color, Material, Mesh, MeshBasicMaterial, MeshPhongMaterial } from "three";
import { DirectSceneRender } from "./PostEffects";
import type { Scene } from "./scene";

export const shadingModes=["wireframe","solid","material","rendered"] as const;
export type ShadingMode=typeof shadingModes[number];
export const shadingLabel:Record<ShadingMode,string>={wireframe:"Wireframe",solid:"Solid",material:"Material Preview",rendered:"Rendered"};

export function WorkbenchRender({mode,lighting}:{mode:Exclude<ShadingMode,"rendered">;lighting:Scene["lighting"]}) {
  const wire=useMemo(()=>new MeshBasicMaterial({color:"#c2c5cb",wireframe:true,toneMapped:false}),[]);
  const solid=useMemo(()=>new MeshPhongMaterial({color:"#b4b7bc",specular:"#202024",shininess:18}),[]);
  const backdrop=useMemo(()=>new Color("#3b3b3b"),[]);
  useEffect(()=>()=>{wire.dispose();solid.dispose();},[wire,solid]);
  useFrame(({scene,gl,camera})=>{
    if(mode==="material")return;
    const saved:[Mesh,Material|Material[]][]=[];
    const bg=scene.background,fog=scene.fog;
    const clear=gl.autoClear;
    // Leave gizmos, grids, shaders with custom vertex transforms, and light helpers alone.
    scene.traverseVisible(object=>{
      if(!(object instanceof Mesh)||object.type==="Line"||object.userData.editorGuide)return;
      const material=object.material;
      const primary=Array.isArray(material)?material[0]:material;
      if(!primary||("isShaderMaterial" in primary&&!object.userData.sceneActorKey))return;
      saved.push([object,material]);object.material=mode==="wireframe"?wire:solid;
    });
    scene.background=backdrop;scene.fog=null;gl.autoClear=true;
    try{gl.render(scene,camera);}
    finally{for(const [mesh,material] of saved)mesh.material=material;scene.background=bg;scene.fog=fog;gl.autoClear=clear;}
  },1);
  return mode==="material"?<DirectSceneRender lighting={lighting}/>:null;
}
