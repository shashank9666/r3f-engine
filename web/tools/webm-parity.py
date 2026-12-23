"""Windows Chrome R3F UI/WebM parity. Run from repo: python web/tools/webm-parity.py OUTPUT_DIR."""
from base64 import b64decode,b64encode
from io import BytesIO
from pathlib import Path
from array import array
import json, math, subprocess, sys, time, urllib.request, wave
from PIL import Image, ImageChops, ImageDraw, ImageFont, ImageStat
from playwright.sync_api import sync_playwright

web=Path(__file__).resolve().parents[1]
out=Path(sys.argv[1]).resolve()
out.mkdir(parents=True,exist_ok=True)
root="http://127.0.0.1:5195"
normal_bloom="--bloom-normal" in sys.argv[2:]
bloom=normal_bloom or "--bloom" in sys.argv[2:]
duration=2.5
audio=out/"440-Hz-test-tone.wav"
with wave.open(str(audio),"wb") as wav:
    wav.setnchannels(1)
    wav.setsampwidth(2)
    wav.setframerate(48000)
    wav.writeframes(array("h",(round(3300*math.sin(2*math.pi*440*i/48000)) for i in range(72000))).tobytes())
mock="""() => {
  window.webmFiles=[];
  window.showSaveFilePicker=async options=>{
    const entry={name:options.suggestedName,parts:[],state:"open"};
    window.webmFiles.push(entry);
    return {createWritable:async()=>({
     write:async part=>entry.parts.push(part),
     close:async()=>{entry.state="closed";},
     abort:async()=>{entry.state="aborted";}
    })};
  };
}"""
js_decode="""async (url) => {
  const v=document.createElement("video");
  v.preload="auto";v.muted=true;v.playsInline=true;
  v.style.cssText="position:fixed;left:0;top:0;width:1px;height:1px;pointer-events:none";
  document.body.appendChild(v);
  try {
    const ended = new Promise((resolve,reject)=>{
      v.addEventListener("ended",()=>resolve(v.currentTime),{once:true});
      v.addEventListener("error",()=>reject(Error("WebM decode failed: "+v.error?.message)),{once:true});
    });
    const stamps=[];let middle=null;
    const frame=new Promise(resolve=>{
      const observe=(_,meta)=>{
        stamps.push(meta.mediaTime);
        if(stamps.length===1) {
          const c=document.createElement("canvas");
          c.width=v.videoWidth;c.height=v.videoHeight;
          c.getContext("2d").drawImage(v,0,0);
          resolve(c.toDataURL());
        }
        if(meta.mediaTime>=0.55 && middle===null){
          const c=document.createElement("canvas");
          c.width=v.videoWidth;c.height=v.videoHeight;
          c.getContext("2d").drawImage(v,0,0);
          middle=c.toDataURL();
        }
        v.requestVideoFrameCallback(observe);
      };
      v.requestVideoFrameCallback(observe);
    });
    v.src=url;
    await v.play();
    const [img,seconds]=await Promise.race([Promise.all([frame,ended]),new Promise((_,reject)=>setTimeout(()=>reject(Error("Decoded video did not play to the end")),13000))]);
    return {img,middle,seconds,lastFrame:stamps.at(-1),frames:stamps.length,width:v.videoWidth,height:v.videoHeight};
  } finally { v.remove(); }
}"""
def delta(a,b):
    return round(sum(ImageStat.Stat(ImageChops.difference(a,b)).mean)/3,4)
def png(data):
    return Image.open(BytesIO(data)).convert("RGB")
def portrait_ref(im, dims):
    w,h=im.size
    sw=min(w,h*9/16); sh=sw*16/9
    return im.resize(dims,Image.Resampling.BILINEAR,box=((w-sw)/2,(h-sh)/2,(w+sw)/2,(h+sh)/2))
with (out/"vite.log").open("w") as log:
    proc=subprocess.Popen(["node","node_modules/vite/bin/vite.js","--host","127.0.0.1","--port","5195","--strictPort"],
        cwd=web,stdout=log,stderr=subprocess.STDOUT,creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0))
    try:
        for _ in range(100):
            if proc.poll() is not None: raise RuntimeError("Vite stopped")
            try: urllib.request.urlopen(root,timeout=1).close(); break
            except Exception: time.sleep(.25)
        with sync_playwright() as pw:
            args=[]
            luid=next((x.split("=",1)[1] for x in sys.argv[2:] if x.startswith("--adapter-luid=")),None)
            want=next((x.split("=",1)[1] for x in sys.argv[2:] if x.startswith("--expect-gpu=")),None)
            if luid: args.extend(["--use-angle=d3d11","--use-adapter-luid="+luid])
            browser=pw.chromium.launch(channel="chrome",headless=True,args=args)
            page=browser.new_page(viewport={"width":1280,"height":860},accept_downloads=True)
            errors=[]
            page.on("pageerror",lambda e:errors.append(str(e)))
            page.on("console",lambda m:errors.append(m.text) if m.type=="error" else None)
            page.add_init_script("("+mock+")()")
            page.goto(root)
            canvas=page.locator("canvas").first
            canvas.wait_for(timeout=20000)
            gpu=page.evaluate("""()=>{const gl=document.querySelector('canvas').getContext('webgl2');
                return gl.getParameter(gl.getExtension('WEBGL_debug_renderer_info').UNMASKED_RENDERER_WEBGL)}""")
            if want: assert want.casefold() in gpu.casefold(),gpu
            page.wait_for_timeout(650)
            page.get_by_role("button",name="Toggle viewport grid").click()
            # The HTML toolbar is not part of the rendered image.
            page.add_style_tag(content=".viewport-tools,.viewport-label{visibility:hidden}"+(" canvas{background:black}" if normal_bloom else ""))
            plain=png(canvas.screenshot())
            page.get_by_role("button",name="Post Effects",exact=True).click()
            page.get_by_text("Anti-Aliasing & Quality",exact=True).click()
            page.locator("select").filter(has=page.locator('option[value="smaa"]')).select_option("smaa")
            page.get_by_role("slider",name="Exposure (EV)").fill("1.2")
            page.get_by_role("slider",name="Bloom Threshold").fill("0.2")
            page.get_by_role("slider",name="Bloom Intensity").fill("0")
            if bloom:
                page.wait_for_timeout(400)
                bloom_off=png(canvas.screenshot())
                page.get_by_role("slider",name="Bloom Intensity").fill("0.2")
                if normal_bloom:
                    page.get_by_text("Blend Functions (all effects)",exact=True).click()
                    page.locator("details").filter(has=page.locator("summary",has_text="Blend Functions (all effects)")).locator("select").first.select_option("25")
            page.get_by_text("Camera & Lens",exact=True).click()
            page.get_by_role("slider",name="Depth of Field").fill("0")
            page.get_by_role("button",name="Post Effects",exact=True).click()
            page.wait_for_timeout(750)
            styled=png(canvas.screenshot())
            styled.save(out/"R3F styled viewport.png")
            assert delta(plain,styled)>6, delta(plain,styled)
            if bloom:
                assert delta(bloom_off,styled)>0.5, "Bloom must visibly change the rendered image"
                page.wait_for_timeout(500)
                assert delta(styled,png(canvas.screenshot()))<0.2,"Static viewport drifted"
            rows=[]; frames=[]
            for name,stream in (("viewport",False),("portrait",True)):
                page.get_by_role("menuitem",name="File",exact=True).click()
                page.get_by_role("menuitem",name="Export Video").click()
                page.get_by_label("Video length").select_option("timed")
                page.get_by_label("Duration (seconds)").fill(str(duration))
                page.get_by_label("Video frame rate").select_option("24")
                page.get_by_label("Video framing").select_option(name)
                page.get_by_label("Start playback with recording").uncheck()
                page.get_by_label("Hide editor guides").uncheck()
                disk=page.get_by_label("Stream to a file")
                target=out/(name+"-parity.webm")
                if stream:
                    disk.check()
                    page.get_by_label("Mastered export audio").set_input_files(str(audio))
                    page.get_by_role("button",name="Start Recording").click()
                    page.wait_for_function("window.webmFiles[0]?.state !== 'open' && !!window.webmFiles.length",timeout=24000)
                    assert page.evaluate("window.webmFiles[0].state")=="closed"
                    data=page.evaluate("""async()=>new Promise(resolve=>{
                      const reader=new FileReader();reader.onload=()=>resolve(reader.result);
                      reader.readAsDataURL(new Blob(window.webmFiles[0].parts,{type:"video/webm"}));
                    })""")
                    target.write_bytes(b64decode(data.split(",",1)[1]))
                else:
                    disk.uncheck()
                    with page.expect_download(timeout=24000) as d:
                        page.get_by_role("button",name="Start Recording").click()
                    d.value.save_as(target)
                encoded=target.read_bytes()
                assert b"V_VP8" in encoded and len(encoded)>1000,(name,len(encoded))
                assert (b"A_OPUS" in encoded)==stream,name
                dec=page.evaluate(js_decode,"data:video/webm;base64,"+b64encode(encoded).decode())
                pixel=png(b64decode(dec.pop("img").split(",",1)[1]))
                mid=dec.pop("middle")
                assert mid,(name,dec,len(encoded),errors)
                middle=png(b64decode(mid.split(",",1)[1]))
                if stream:
                    assert pixel.width*16==pixel.height*9,pixel.size
                    expected=portrait_ref(styled,pixel.size); off=portrait_ref(plain,pixel.size)
                else:
                    assert pixel.size==styled.size,(pixel.size,styled.size)
                    expected=styled;off=plain
                row={"format":name,"bytes":len(encoded),"audio":stream,"decode":dec,"viewportRgbDelta":delta(expected,pixel),
                     "middleViewportRgbDelta":delta(expected,middle),"firstMiddleRgbDelta":delta(pixel,middle),"untreatedViewportRgbDelta":delta(off,pixel)}
                print(json.dumps(row),flush=True)
                assert max(row["viewportRgbDelta"],row["middleViewportRgbDelta"]) < 5.0,row
                assert row["firstMiddleRgbDelta"]<3.0,row
                assert row["untreatedViewportRgbDelta"] > row["viewportRgbDelta"] + 5.0,row
                assert dec["frames"]>4 and abs(dec["seconds"]-duration)<.50,row
                frames.append((name,pixel));rows.append(row)
            assert not errors,errors
            browser.close()
        board=Image.new("RGB",(1400,465),"#101723")
        draw=ImageDraw.Draw(board)
        font=ImageFont.truetype("C:/Windows/Fonts/segoeuib.ttf",18)
        for x,label,im in [(9,"Styled viewport (source)",styled),(556,"Decoded full-viewport WebM",frames[0][1]),
                           (1118,"Decoded 9:16 + Opus",frames[1][1])]:
            draw.text((x,9),label,font=font,fill="white")
            copy=im.copy();copy.thumbnail((525,420));board.paste(copy,(x,40))
        board.save(out/"R3F WebM Export Parity.png")
        (out/"results.json").write_text(json.dumps({"gpu":gpu,"bloom":"normal" if normal_bloom else "add" if bloom else "off","requestedSeconds":duration,"results":rows},indent=2)+"\n",encoding="utf-8")
    finally:
        proc.terminate()
        proc.wait(timeout=15)
