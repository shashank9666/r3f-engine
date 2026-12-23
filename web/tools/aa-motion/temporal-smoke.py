"""Compare the settled temporal preview and camera cuts, without encoding a video."""
from base64 import b64decode
from io import BytesIO
from pathlib import Path
import json, subprocess, sys, time, urllib.request
from PIL import Image, ImageChops, ImageDraw, ImageFont, ImageStat
from playwright.sync_api import sync_playwright

web=Path(__file__).resolve().parents[2]
out=Path(sys.argv[1]).resolve()
out.mkdir(parents=True,exist_ok=True)
root="http://127.0.0.1:5194"
route=root+"/tools/aa-motion/"
def decode(url):
    return Image.open(BytesIO(b64decode(url.split(",",1)[1]))).convert("RGB")
def diff(a,b):
    return round(sum(ImageStat.Stat(ImageChops.difference(a,b)).mean)/3,6)
with (out/"temporal-vite.log").open("w") as log:
    proc=subprocess.Popen(["node","node_modules/vite/bin/vite.js","--host","127.0.0.1","--port","5194","--strictPort"],
        cwd=web, stdout=log, stderr=subprocess.STDOUT, creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0))
    try:
        for _ in range(100):
            if proc.poll() is not None: raise RuntimeError("Vite stopped")
            try: urllib.request.urlopen(route,timeout=1).close(); break
            except Exception: time.sleep(.2)
        with sync_playwright() as player:
            args=[]
            luid=next((x.split("=",1)[1] for x in sys.argv[2:] if x.startswith("--adapter-luid=")),None)
            expected=next((x.split("=",1)[1] for x in sys.argv[2:] if x.startswith("--expect-gpu=")),None)
            if luid: args.extend(["--use-angle=d3d11","--use-adapter-luid="+luid])
            browser=player.chromium.launch(channel="chrome",headless=True,args=args)
            device=[]
            captures={}
            errors=[]
            for mode in ("smaa","temporal"):
                page=browser.new_page(viewport={"width":1280,"height":720},device_scale_factor=1)
                page.on("console",lambda m: errors.append(m.text) if m.type=="error" else None)
                page.on("pageerror",lambda err:errors.append(str(err)))
                page.goto(route+"?aa="+mode)
                page.wait_for_function("!!window.aaBench")
                page.wait_for_timeout(900)
                gpu=page.evaluate("""()=>{const gl=document.querySelector('canvas').getContext('webgl2');
                    return gl.getParameter(gl.getExtension('WEBGL_debug_renderer_info').UNMASKED_RENDERER_WEBGL)}""")
                if expected: assert expected.casefold() in gpu.casefold(),gpu
                device.append(gpu)
                def grab(t): return decode(page.evaluate("t=>window.aaBench.grab(t)",t))
                first=grab(.18)
                for _ in range(13): settled=grab(.18)
                cut=grab(.82)
                motion=[grab(t) for t in (.80,.79,.77,.75)]
                captures[mode]=(first,settled,cut,motion)
                page.close()
            page=browser.new_page(viewport={"width":2560,"height":1440},device_scale_factor=1)
            page.goto(route+"?aa=off")
            page.wait_for_function("!!window.aaBench")
            page.wait_for_timeout(350)
            gold=decode(page.evaluate("()=>window.aaBench.grab(.18)")).resize((1280,720),Image.Resampling.BOX)
            page.close()
            page=browser.new_page(viewport={"width":1440,"height":900})
            page.on("pageerror",lambda err:errors.append(str(err)))
            page.on("console",lambda m:errors.append(m.text) if m.type=="error" else None)
            page.goto(root)
            page.get_by_role("button",name="Post Effects",exact=True).click()
            page.get_by_text("Anti-Aliasing & Quality",exact=True).click()
            mode=page.locator("select").filter(has=page.locator("option[value='static-temporal']"))
            mode.select_option("static-temporal")
            page.wait_for_timeout(900)
            assert mode.input_value()=="static-temporal"
            mode.select_option("smaa")
            page.wait_for_timeout(500)
            browser.close()
        assert not errors,errors
        s,c=captures["smaa"],captures["temporal"]
        crop=(250,260,790,520)
        results={"smaaDeltaTo2x":diff(s[1].crop(crop),gold.crop(crop)),
                 "temporalDeltaTo2x":diff(c[1].crop(crop),gold.crop(crop)),
                 "gpu":device[0],"frameSize":s[0].size,"settledDelta":diff(s[1],c[1]),
                 "cutDelta":diff(s[2],c[2]),"movingDelta":max(diff(a,b) for a,b in zip(s[3],c[3])),
                 "editorSelects":True}
        print(json.dumps(results),flush=True)
        assert all(x.size==(1280,720) for data in captures.values() for x in data[:3])
        assert results["settledDelta"] > .015, results
        assert results["temporalDeltaTo2x"] < results["smaaDeltaTo2x"], results
        assert results["cutDelta"] < .015 and results["movingDelta"] < .015, results
        board=Image.new("RGB",(1104,584),"#121821")
        draw=ImageDraw.Draw(board)
        font=ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf",17)
        cases=[("SMAA | stopped",s[1]),("Temporal + SMAA | stopped",c[1]),("SMAA | cut frame",s[2]),("Temporal | cut falls back to SMAA",c[2])]
        for i,(label,image) in enumerate(cases):
            x=i%2*552+6; y=i//2*292+4
            draw.text((x,y),label,font=font,fill="white")
            board.paste(image.crop((250,260,790,520)),(x,y+22))
        board.save(out/"R3F Static Temporal AA - Cut Test.png")
        (out/"temporal-results.json").write_text(json.dumps(results,indent=2)+"\n",encoding="utf-8")
    finally:
        proc.terminate()
        proc.wait(timeout=15)
