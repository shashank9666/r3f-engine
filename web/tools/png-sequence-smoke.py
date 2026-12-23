"""Run from repo: python web/tools/png-sequence-smoke.py OUTPUT_DIR (Chrome, Playwright, Pillow)."""
import base64
from io import BytesIO
import json
import hashlib
import struct
import subprocess
import sys
import time
import urllib.request
from pathlib import Path
from PIL import Image,ImageChops,ImageStat
from playwright.sync_api import sync_playwright

web = Path(__file__).resolve().parents[1]
out = Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=True)
root = "http://127.0.0.1:5196"
with_strips = "--strips" in sys.argv[2:]
with_actors = with_strips or "--actors" in sys.argv[2:]
with_vrm = "--vrm" in sys.argv[2:]
with_project = with_actors or with_vrm or "--project" in sys.argv[2:]
with_cuts = with_project or "--cuts" in sys.argv[2:]

def option_path(flag):
    return Path(next(arg.split("=",1)[1] for arg in sys.argv[2:] if arg.startswith(flag+"=")))

def scene(path,color=None):
    """One camera-facing, unlit quad with a one-second linear translation."""
    vertices = struct.pack("<12f", -1,0,.4, 1,0,.4, 1,2,.4, -1,2,.4)
    index = struct.pack("<6H", 0,1,2,0,2,3)
    times = struct.pack("<2f", 0,1)
    translation = struct.pack("<6f", -1,0,0, 1,0,0)
    chunks = [vertices,index,times,translation]
    binary = b"".join(chunks)
    data = {
        "asset":{"version":"2.0"},"extensionsUsed":["KHR_materials_unlit"],
        "scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0,"name":"Marker"}],
        "materials":[{"doubleSided":True,"extensions":{"KHR_materials_unlit":{}},
                      "pbrMetallicRoughness":{"baseColorFactor":color or [1,.04,.03,1]}}],
        "meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1,"material":0}]}],
        "animations":[{"name":"Marker slide","samplers":[{"input":2,"output":3,"interpolation":"LINEAR"}],
                       "channels":[{"sampler":0,"target":{"node":0,"path":"translation"}}]}],
        "buffers":[{"byteLength":len(binary)}],
        "bufferViews":[{"buffer":0,"byteOffset":sum(len(x) for x in chunks[:i]),"byteLength":len(chunk)}
                       for i,chunk in enumerate(chunks)],
        "accessors":[{"bufferView":0,"componentType":5126,"count":4,"type":"VEC3","min":[-1,0,.4],"max":[1,2,.4]},
                     {"bufferView":1,"componentType":5123,"count":6,"type":"SCALAR"},
                     {"bufferView":2,"componentType":5126,"count":2,"type":"SCALAR","min":[0],"max":[1]},
                     {"bufferView":3,"componentType":5126,"count":2,"type":"VEC3"}]
    }
    metadata = json.dumps(data).encode()
    metadata += b" " * (-len(metadata) % 4)
    path.write_bytes(struct.pack("<4sII",b"glTF",2,28+len(metadata)+len(binary))
                     + struct.pack("<I4s",len(metadata),b"JSON")+metadata
                     + struct.pack("<I4s",len(binary),b"BIN\0")+binary)

mock = r"""() => {
  window.exports = [];
  const missing=()=>new DOMException("Missing","NotFoundError");
  function dir(files,path=""){
    return {
      getDirectoryHandle:async (name,opts)=>{
        const prefix=path+name+"/";
        if(!opts?.create&&!Object.keys(files).some(f=>f.startsWith(prefix))) throw missing();
        return dir(files,prefix);
      },
      getFileHandle:async (name,opts)=>{
        const key=path+name;
        if(!opts?.create&&!(key in files))throw missing();
        return {
          getFile:async()=>new File([files[key]],name),
          createWritable:async()=>{
            let value;
            return {write:async data=>value=data,close:async()=>{files[key]=value},abort:async()=>{}};
          }
        };
      }
    };
  }
  window.showDirectoryPicker = async opts => {
    if(opts.id==="r3f-studio-project"&&opts.mode==="read"){
      if(!window.savedFolder)throw missing();
      return dir(window.savedFolder);
    }
    return {getDirectoryHandle:async (name,options)=>{
      if(!options?.create)throw missing();
      const files={};window.exports.push({name,files});
      if(opts.id==="r3f-studio-project")window.savedFolder=files;
      return dir(files);
    }};
  };
}"""
def centroid(file):
    im=Image.open(file).convert("RGB")
    xs=[i%im.width for i,(r,g,b) in enumerate(im.getdata()) if r>120 and r>g*1.75 and r>b*1.75]
    assert len(xs)>300,(file,len(xs))
    return sum(xs)/len(xs)

model=out/"animated-marker.glb"
scene(model)
with (out/"vite.log").open("w") as log:
    proc=subprocess.Popen(["node","node_modules/vite/bin/vite.js","--host","127.0.0.1","--port","5196","--strictPort"],
       cwd=web,stdout=log,stderr=subprocess.STDOUT,creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0))
    try:
        for _ in range(100):
            if proc.poll() is not None: raise RuntimeError("Vite stopped")
            try: urllib.request.urlopen(root,timeout=1).close(); break
            except OSError: time.sleep(.25)
        with sync_playwright() as pw:
            luid=next((s.partition("=")[2] for s in sys.argv[2:] if s.startswith("--adapter-luid=")),None)
            args=["--use-angle=d3d11","--use-adapter-luid="+luid] if luid else []
            browser=pw.chromium.launch(channel="chrome",headless=True,args=args)
            page=browser.new_page(viewport={"width":1200,"height":800})
            errors=[]
            page.on("pageerror",lambda e:errors.append(str(e)))
            page.add_init_script("("+mock+")()")
            page.goto(root)
            page.locator('input[aria-label="Local GLB file"]').set_input_files(model)
            page.wait_for_function("document.body.innerText.includes('Imported model')")
            gpu=page.evaluate("""()=>{const gl=document.querySelector('canvas').getContext('webgl2');
                return gl.getParameter(gl.getExtension('WEBGL_debug_renderer_info').UNMASKED_RENDERER_WEBGL)}""")
            def encode(index,first,last):
                page.get_by_role("menuitem",name="Render",exact=True).click()
                page.get_by_role("menuitem",name="Export PNG Sequence").click()
                page.get_by_role("spinbutton",name="First frame").fill(str(first))
                page.get_by_role("spinbutton",name="Last frame").fill(str(last))
                page.get_by_role("button",name="Choose output folder").click()
                page.wait_for_function("i=>!!window.exports[i]?.files['sequence.json']",arg=index,timeout=35000)
                return page.evaluate("""async i=>{const output={};
                  for(const [name,data] of Object.entries(window.exports[i].files)){
                    output[name]=typeof data==="string"?data:await new Promise(resolve=>{
                       const r=new FileReader();r.onload=()=>resolve(r.result);r.readAsDataURL(data);
                    });
                  }
                  return output;
                }""",index)
            first,last=6,18
            if with_cuts:
                for name in ("Perspective Camera","Orthographic Camera"):
                    page.get_by_role("menuitem",name="Add",exact=True).click()
                    page.get_by_role("menuitem",name=name,exact=True).click()
                actor_files=[]
                if with_actors:
                    for name,color,x,start,speed in [
                        ("green-actor.glb",[.01,1,.01,1],-2.2,1,1),
                        ("blue-actor.glb",[.01,.02,1,1],2.9,10,2),
                    ]:
                        asset=out/name
                        actor_files.append(asset)
                        scene(asset,color)
                        page.locator('input[aria-label="Import model into current scene"]').set_input_files(asset)
                        page.wait_for_function("""name=>document.querySelector('input[aria-label="Object name"]')?.value===name""",arg=name)
                        clip_select=page.get_by_label("Actor clip",exact=True)
                        clip_select.select_option("0")
                        page.get_by_label("Actor start frame (24 fps)",exact=True).wait_for(state="visible")
                        for label,value in [("Location X",x),("Location Y",.4),("Location Z",1),
                                            ("Scale X",.45),("Scale Y",.45),("Scale Z",.45),
                                            ("Actor start frame (24 fps)",start),("Actor playback speed",speed)]:
                            field=page.get_by_label(label,exact=True)
                            field.fill(str(value))
                            field.press("Enter")
                        if with_strips and name.startswith("green"):
                            page.get_by_role("button",name="Enable Clip Strips",exact=True).click()
                            for index,start,source_in,source_out,fade in [(2,10,5,18,3),(3,15,12,23,2)]:
                                page.get_by_role("button",name="Add Clip Strip",exact=True).click()
                                for label,value in [("start frame",start),("source in",source_in),("source out",source_out),("fade frames",fade)]:
                                    field=page.get_by_label(f"Strip {index} {label}",exact=True)
                                    field.fill(str(value))
                                    field.press("Enter")
                            lane=page.get_by_role("region",name="Actor clip lanes")
                            lane.get_by_role("button",name=f"{name}: Marker slide at frame 15",exact=True).click()
                            assert page.get_by_label("Current frame",exact=True).inner_text()=="15"
                            page.screenshot(path=out/"Actor clip strips.png")
                motion_path=None
                if with_vrm:
                    motion_path=option_path("--motion")
                    for index,option in enumerate(("--vrm-a","--vrm-b")):
                        asset=option_path(option)
                        actor_files.append(asset)
                        page.locator('input[aria-label="Import model into current scene"]').set_input_files(asset)
                        page.wait_for_function("""name=>document.querySelector('input[aria-label="Object name"]')?.value===name""",arg=asset.name)
                        for i in range(2 if index==0 else 1):
                            with page.expect_file_chooser() as chooser:
                                page.get_by_role("button",name="Import Actor VRMA",exact=True).click()
                            chooser.value.set_files(motion_path)
                            page.get_by_label("Actor clip",exact=True).locator("option").nth(i+1).wait_for(state="attached")
                            print(f"Actor {index+1}: imported motion {i+1}",flush=True)
                        for label,value in [("Location X",(-1.5,2.4)[index]),("Location Y",.25),("Location Z",3.7),
                                            ("Scale X",2),("Scale Y",2),("Scale Z",2),
                                            ("Actor start frame (24 fps)",(1,10)[index]),("Actor playback speed",(1,2)[index])]:
                            field=page.get_by_label(label,exact=True)
                            field.fill(str(value))
                            field.press("Enter")
                        if index==0:
                            page.get_by_label("Actor blend clip",exact=True).select_option("1")
                            for label,value in [("Actor blend start frame",9),("Actor blend duration (frames)",7)]:
                                field=page.get_by_label(label,exact=True)
                                field.fill(str(value))
                                field.press("Enter")
                def add_cut(frame,camera):
                    page.get_by_label("Camera cut frame",exact=True).fill(str(frame))
                    page.get_by_label("Cut camera",exact=True).select_option(label=camera)
                    page.get_by_role("button",name="Set cut",exact=True).click()
                perspective,ortho="Perspective Camera","Orthographic Camera"
                first,last=6,18
                # Export independent reference passes for each scene camera.
                add_cut(1,perspective)
                ref_a=encode(0,first,last)
                print("Perspective reference exported",flush=True)
                add_cut(1,ortho)
                ref_b=encode(1,first,last)
                edit=[(1,perspective),(9,ortho),(12,perspective),(15,ortho),(18,perspective)]
                for frame,camera in edit:
                    add_cut(frame,camera)
                cut_export=encode(2,first,last)
                print("Five-cut reference exported",flush=True)
                repeats=encode(3,first,last)
                reopened=None
                if with_project:
                    def file_action(name):
                        page.get_by_role("menuitem",name="File",exact=True).click()
                        page.get_by_role("menuitem",name=name,exact=True).click()
                    file_action("Save Project Folder")
                    page.wait_for_function("!!window.savedFolder?.['project.json']")
                    project,asset64=page.evaluate("""async()=>{
                      const files=window.savedFolder;
                      const project=JSON.parse(await files['project.json'].text());
                      const path=project.assets[0].files[0].path;
                      const encoded=await new Promise(resolve=>{
                        const r=new FileReader();r.onload=()=>resolve(r.result);r.readAsDataURL(files[path]);
                      });
                      return [project,encoded.split(',')[1]];
                    }""")
                    assert base64.b64decode(asset64)==model.read_bytes()
                    assert len(project["state"]["cameras"])==2
                    assert len(project["state"]["tracks"][0]["cuts"])==5
                    if with_actors:
                        actors=project["state"]["actors"]
                        assert [row["track"]["startFrame"] for row in actors]==[0,9],actors
                        assert [row["track"]["speed"] for row in actors]==[1,2],actors
                        if with_strips:
                            strips=actors[0]["track"]["strips"]
                            assert len(strips)==3,strips
                            assert [(x["startFrame"],x["inFrame"],x.get("outFrame"),x["fade"]) for x in strips]==[(0,0,None,0),(9,4,17,3),(14,11,22,2)],strips
                        bundles=project["assets"][1:]
                        assert len(bundles)==2,bundles
                        for bundle,asset in zip(bundles,actor_files):
                            payload=page.evaluate("""async path=>Array.from(new Uint8Array(
                              await window.savedFolder[path].arrayBuffer()))""",bundle["files"][0]["path"])
                            assert bytes(payload)==asset.read_bytes()
                    if with_vrm:
                        actors=project["state"]["actors"]
                        assert [row["motionCount"] for row in actors]==[2,1],actors
                        assert actors[0]["track"]["blend"]=={"clip":1,"startFrame":8,"frames":7},actors
                        assert [row["track"]["startFrame"] for row in actors]==[0,9],actors
                        bundles=project["assets"][1:]
                        assert len(bundles)==5,bundles
                        for bundle,asset in zip(bundles,[actor_files[0],motion_path,motion_path,actor_files[1],motion_path]):
                            digest=page.evaluate("""async path=>{
                              const bytes=await window.savedFolder[path].arrayBuffer();
                              return Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),
                                n=>n.toString(16).padStart(2,"0")).join("");
                            }""",bundle["files"][0]["path"])
                            assert digest==hashlib.sha256(asset.read_bytes()).hexdigest()
                    file_action("Close Model")
                    page.get_by_label("Camera cuts",exact=True).wait_for(state="hidden")
                    file_action("Open Project Folder")
                    print("Opening saved project",flush=True)
                    page.wait_for_function("document.body.innerText.includes('Opened project folder.')")
                    for frame,_ in edit:
                        page.get_by_label(f"Remove cut at frame {frame}",exact=True).wait_for(state="visible",timeout=10000)
                    reopened=encode(5,first,last)
                    assert reopened["sequence.json"]==cut_export["sequence.json"]
                    if with_strips:
                        page.get_by_role("region",name="Actor clip lanes").get_by_role("button",name="green-actor.glb: Marker slide at frame 15",exact=True).click()
                        page.get_by_role("button",name="Remove strip 3",exact=True).click()
                        without_third=encode(6,first,last)
                def pixels(a,b):
                    ia,ib=[Image.open(BytesIO(base64.b64decode(x.split(",",1)[1]))).convert("RGB") for x in (a,b)]
                    assert ia.size==ib.size,(ia.size,ib.size)
                    return sum(ImageStat.Stat(ImageChops.difference(ia,ib)).mean)/3
                assert cut_export["sequence.json"]==repeats["sequence.json"]
                results=[]
                manifest=json.loads(cut_export.pop("sequence.json"))
                assert manifest["cameraCutFramesPerSecond"]==24
                assert [(c["frame"]+1,c["cameraName"]) for c in manifest["cameraCuts"]]==edit,manifest
                for frame in range(first,last+1):
                    name=f"frame_{frame:06}.png"
                    camera=next(camera for cut,camera in reversed(edit) if frame+1>=cut)
                    expected=ref_a if camera==perspective else ref_b
                    other=ref_b if expected is ref_a else ref_a
                    metrics={"frame":frame,"expected":pixels(cut_export[name],expected[name]),
                             "other":pixels(cut_export[name],other[name]),"repeat":pixels(cut_export[name],repeats[name])}
                    results.append(metrics)
                    (out/name).write_bytes(base64.b64decode(cut_export[name].split(",",1)[1]))
                print(json.dumps({"adapter":gpu,"manifest":manifest,"comparisons":results},indent=2),flush=True)
                assert all(row["expected"]<.05 and row["repeat"]<.05 and row["other"]>2 for row in results),results
                if with_actors:
                    def marker_x(frame,channel):
                        data=ref_a[f"frame_{frame:06}.png"]
                        im=Image.open(BytesIO(base64.b64decode(data.split(",",1)[1]))).convert("RGB")
                        xs=[i%im.width for i,c in enumerate(im.getdata()) if c[channel]>160 and
                            all(c[channel]>c[j]*1.4 for j in range(3) if j!=channel)]
                        assert len(xs)>100,(frame,channel,len(xs))
                        return sum(xs)/len(xs)
                    green=[marker_x(f,1) for f in (6,8,13)]
                    blue=[marker_x(f,2) for f in (6,8,13)]
                    assert abs(green[0]-green[1])>1 and abs(blue[0]-blue[1])<.2 and abs(blue[1]-blue[2])>2,(green,blue)
                    print(f"Independent motion: green {green}, delayed blue {blue}",flush=True)
                if with_strips:
                    before=pixels(cut_export["frame_000013.png"],without_third["frame_000013.png"])
                    after=pixels(cut_export["frame_000017.png"],without_third["frame_000017.png"])
                    assert before==0 and after>.005,(before,after)
                    print(f"Third strip: pre-transition delta {before:.5f}, post-transition delta {after:.5f}",flush=True)
                if with_vrm:
                    # Disable just the first actor's blend. Compare the images with all other settings unchanged.
                    page.get_by_role("region",name="Outliner",exact=True).get_by_role("button",name=actor_files[0].name,exact=True).click()
                    page.get_by_label("Actor blend clip",exact=True).select_option("")
                    no_blend=encode(6,first,last)
                    before=pixels(cut_export["frame_000007.png"],no_blend["frame_000007.png"])
                    after=pixels(cut_export["frame_000013.png"],no_blend["frame_000013.png"])
                    assert before<.02 and after>.02,(before,after)
                    print(f"Visible VRM crossfade: pre-fade delta {before:.5f}, mid-fade delta {after:.5f}",flush=True)
                if reopened:
                    difference=max(pixels(cut_export[name],reopened[name]) for name in cut_export)
                    if with_vrm:
                        assert difference<.0001,difference
                        print(f"VRM round trip: maximum mean RGB difference over 13 frames: {difference:.9f} levels (0-255).",flush=True)
                    else:
                        assert difference==0,difference
                        print("Round trip: original source bytes, two cameras and five cuts restored; all 13 decoded PNG frames pixel-identical.",flush=True)
                assert not errors,errors
                browser.close()
                sys.exit(0)
            saved=encode(0,first,last)
            repeated=encode(1,first,last)
            manifest=json.loads(saved.pop("sequence.json"))
            assert manifest==json.loads(repeated.pop("sequence.json"))
            assert manifest["framesPerSecond"]==24 and manifest["frameCount"]==13,manifest
            assert manifest["firstFrame"]==first and manifest["lastFrame"]==last,manifest
            assert saved==repeated,"repeat export produced different PNGs"
            expected=[f"frame_{i:06}.png" for i in range(first,last+1)]
            assert list(saved)==expected,list(saved)
            xs=[]
            for name,data in saved.items():
                f=out/name
                f.write_bytes(base64.b64decode(data.split(",",1)[1]))
                with Image.open(f) as img:
                    assert img.size==(manifest["width"],manifest["height"])
                xs.append(centroid(f))
            assert abs(xs[-1]-xs[0])>20,xs
            assert all((b-a)*(xs[-1]-xs[0])>0 for a,b in zip(xs,xs[1:])),xs
            assert not errors,errors
            print(json.dumps({"adapter":gpu,"manifest":manifest,"centroids":xs,"repeat":"byte-identical"},indent=2))
            browser.close()
    finally:
        proc.terminate()
        proc.wait(timeout=15)
