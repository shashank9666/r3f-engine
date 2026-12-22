import bpy, sys
from pathlib import Path
out=Path(sys.argv[sys.argv.index('--')+1])
out.mkdir(parents=True,exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.mesh.primitive_cube_add(size=1.3)
obj=bpy.context.object
obj.name='R3F Sample Cube'
bpy.ops.object.modifier_add(type='BEVEL')
obj.modifiers[-1].width=.12
obj.modifiers[-1].segments=3
bpy.ops.object.modifier_apply(modifier=obj.modifiers[-1].name)
mat=bpy.data.materials.new('R3F Teal')
mat.diffuse_color=(.03,.54,.45,1)
obj.data.materials.append(mat)
bpy.ops.export_scene.gltf(filepath=str(out/'loader-sample.glb'),export_format='GLB',use_selection=True)
bpy.ops.export_scene.fbx(filepath=str(out/'loader-sample.fbx'),use_selection=True,object_types={'MESH'},add_leaf_bones=False)
