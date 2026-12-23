"""Windows Chrome; from repo: python web/tools/aa-motion/run.py OUTPUT_DIR."""
import json
import math
import subprocess
import sys
import time
import urllib.request
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageFont, ImageStat
from playwright.sync_api import sync_playwright

web = Path(__file__).resolve().parents[2]
out = Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=True)
root = "http://127.0.0.1:5191"
route = root + "/tools/aa-motion/"
sizes = [(1280,720), (1920,1080)]
modes = ["off","fxaa","smaa","msaa4"]
samples = [0.18, 0.51, 0.84]
rows = []
def quantiles(values):
    if not values: return None
    v = sorted(values)
    return {"n":len(v), "median":round(v[len(v)//2],3), "p95":round(v[math.ceil(.95*len(v))-1],3)}
def snap(page, t):
    page.evaluate("t=>window.aaBench.seek(t)", t)
    page.evaluate("()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))")
    from io import BytesIO
    return Image.open(BytesIO(page.locator("canvas").screenshot(timeout=25000))).convert("RGB")
def camera_crop(im):
    w,h=im.size
    return im.crop((int(.20*w),int(.30*h),int(.88*w),int(.80*h)))
with (out/"vite.log").open("w") as log:
    server = subprocess.Popen(["node","node_modules/vite/bin/vite.js","--host","127.0.0.1","--port","5191","--strictPort"],
        cwd=web, stdout=log, stderr=subprocess.STDOUT, creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0))
    try:
        for _ in range(100):
            if server.poll() is not None: raise RuntimeError("Vite terminated")
            try: urllib.request.urlopen(route,timeout=1).close(); break
            except Exception: time.sleep(.2)
        with sync_playwright() as p:
            args = ["--enable-unsafe-swiftshader"]
            # Flags affect only this temporary benchmark browser.
            luid=next((x.split("=",1)[1] for x in sys.argv[2:] if x.startswith("--adapter-luid=")),None)
            expected=next((x.split("=",1)[1] for x in sys.argv[2:] if x.startswith("--expect-gpu=")),None)
            if luid: args += ["--use-angle=d3d11","--use-adapter-luid="+luid]
            browser = p.chromium.launch(channel="chrome",headless=True,args=args)
            for w,h in sizes:
                ref=browser.new_page(viewport={"width":w*2,"height":h*2},device_scale_factor=1)
                ref.goto(route+"?aa=off"); ref.wait_for_function("!!window.aaBench")
                gold=[snap(ref,t).resize((w,h),Image.Resampling.BOX) for t in samples]
                ref.close()
                board = Image.new("RGB",(1712, 784),"#101722")
                draw = ImageDraw.Draw(board)
                font=ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf",17)
                for col,mode in enumerate(modes):
                    page=browser.new_page(viewport={"width":w,"height":h},device_scale_factor=1)
                    errors=[]
                    page.on("pageerror",lambda e:errors.append(str(e)))
                    page.on("console",lambda m:errors.append(m.text) if m.type=="error" else None)
                    page.goto(route+"?aa="+mode); page.wait_for_function("!!window.aaBench")
                    page.evaluate("()=>new Promise(r=>setTimeout(r,750))")
                    imgs=[snap(page,t) for t in samples]
                    assert all(x.size==(w,h) for x in imgs)
                    perf=page.evaluate("()=>Promise.race([window.aaBench.measure(),new Promise((_,reject)=>setTimeout(()=>reject(new Error('frame samples timed out')),45000))])")
                    assert perf["canvas"]==[w,h] and not errors, (perf,errors)
                    if expected and expected.casefold() not in perf["gpu"].casefold():
                        raise RuntimeError(f"Expected {expected}; actual adapter: {perf['gpu']}")
                    row={"size":[w,h],"mode":mode,"gpu":perf["gpu"],"gpuMs":quantiles(perf["gpuMs"]),
                        "intervalMs":quantiles(perf["intervalsMs"]),
                        "meanDiffTo2x":round(sum(sum(ImageStat.Stat(ImageChops.difference(camera_crop(a),camera_crop(b))).mean)/3
                                               for a,b in zip(imgs,gold))/len(samples),3)}
                    rows.append(row);print(json.dumps(row),flush=True)
                    draw.text((col*428+5,6),mode.upper()+" | "+str(w)+"x"+str(h),font=font,fill="white")
                    for i,im in enumerate(imgs): board.paste(im.resize((424,238)),(col*428+2,33+i*249))
                    page.close()
                board.save(out/f"R3F AA motion {h}p.png")
            browser.close()
        (out/"results.json").write_text(json.dumps({"frames":samples,"rows":rows},indent=2)+"\n",encoding="utf-8")
    finally:
        server.terminate()
        server.wait(timeout=15)
