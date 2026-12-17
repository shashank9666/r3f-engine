import { Suspense, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { Canvas, useThree } from "@react-three/fiber";
import { Physics, RigidBody, BallCollider, CuboidCollider } from "@react-three/rapier";
import { EffectComposer, ToneMapping, Vignette } from "@react-three/postprocessing";
import { Color, MathUtils, PerspectiveCamera, Vector3 } from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { ToneMappingMode } from "postprocessing";
import example from "../../scenes/drop-yard.json";
import { schema, type SceneObject, type Scene } from "./scene";
import "./style.css";

function Camera({ reset, shot }: { reset: number; shot: Scene["shot_camera"] }) {
  const { camera, gl, size } = useThree();
  useEffect(() => {
    const orbit = new OrbitControls(camera, gl.domElement);
    orbit.target.set(0, 1.12, 0);
    camera.position.set(9.6, 10.22, 15.66);
    if (shot) {
      orbit.target.fromArray(shot.focus);
      camera.position.copy(orbit.target).add(new Vector3(
        Math.sin(shot.yaw) * Math.cos(shot.pitch),
        Math.sin(shot.pitch),
        Math.cos(shot.yaw) * Math.cos(shot.pitch),
      ).multiplyScalar(shot.radius));
    }
    orbit.minDistance = 0.4;
    orbit.maxDistance = 750;
    orbit.update();
    return () => orbit.dispose();
  }, [camera, gl, reset, shot]);
  useEffect(() => {
    if (camera instanceof PerspectiveCamera) {
      camera.fov = MathUtils.radToDeg(2 * Math.atan(0.505 / Math.min(1.30, size.width / size.height)));
      camera.updateProjectionMatrix();
    }
  }, [camera, size]);
  return null;
}

function StageLight({ settings }: { settings: Scene["lighting"] }) {
  const { gl } = useThree();
  const brightness = settings?.sky_brightness ?? 1;
  const ev = settings?.exposure_ev ?? 0;
  const baseSun = new Vector3(-0.56, 0.86, 0.35).normalize();
  const az = settings?.sun_azimuth === undefined
    ? Math.atan2(baseSun.x, baseSun.z) : MathUtils.degToRad(settings.sun_azimuth);
  const el = settings?.sun_elevation === undefined
    ? Math.asin(baseSun.y) : MathUtils.degToRad(settings.sun_elevation);
  const sun = new Vector3(Math.sin(az) * Math.cos(el), Math.sin(el), Math.cos(az) * Math.cos(el)).multiplyScalar(16);
  // Match the native Y-up sun direction; the browser's material/sky model remains independent.
  const background = new Color("#576f86").multiplyScalar(brightness * 2 ** ev);
  useEffect(() => { gl.toneMappingExposure = 2 ** ev; }, [gl, ev]);
  return <>
    <color attach="background" args={[background]} />
    <fog attach="fog" args={[background, 23, 65]} />
    <hemisphereLight args={["#e0eeff", "#787680", 1.75 * brightness]} />
    <directionalLight
      position={sun} intensity={sun.y > 0 ? 2.45 : 0} color="#fff3dd" castShadow={sun.y > 0}
      shadow-mapSize={[2048, 2048]} shadow-bias={-0.0002} shadow-normalBias={0.015}
      shadow-camera-left={-12} shadow-camera-right={12}
      shadow-camera-top={12} shadow-camera-bottom={-12}
    />
  </>;
}

function Body({ object }: { object: SceneObject }) {
  const [x, y, z] = object.size;
  const [rx, ry, rz] = object.rotation.map(MathUtils.degToRad);
  const [r, g, b] = object.color;
  const color = new Color((r << 16) | (g << 8) | b);
  const sphere = object.shape === "sphere";
  const contact = { friction: object.friction, restitution: object.restitution };
  return (
    <RigidBody
      type={object.dynamic ? "dynamic" : "fixed"}
      position={object.position}
      rotation={[rx, ry, rz]}
      ccd={object.dynamic}
      colliders={false}
    >
      {sphere
        ? <BallCollider args={[x / 2]} {...contact} />
        : <CuboidCollider args={[x / 2, y / 2, z / 2]} {...contact} />}
      <mesh castShadow receiveShadow>
        {sphere
          ? <sphereGeometry args={[x / 2, 48, 32]} />
          : <boxGeometry args={object.size} />}
        <meshStandardMaterial color={color} roughness={0.46} />
      </mesh>
    </RigidBody>
  );
}

function Preview() {
  const [scene, setScene] = useState<Scene>(() => schema.parse(example));
  const [revision, reload] = useState(0);
  const [camera, home] = useState(0);
  const [playing, play] = useState(false);
  const [error, showError] = useState("");
  const input = useRef<HTMLInputElement>(null);

  function stop() {
    play(false);
    reload((n) => n + 1);
  }

  async function open(file: File) {
    try {
      if (file.size > 1024 * 1024) throw Error("Scene files must be 1 MiB or smaller.");
      const parsed = schema.safeParse(JSON.parse(await file.text()));
      if (!parsed.success) {
        const issue = parsed.error.issues[0];
        throw Error(issue.path.join(".") + " · " + issue.message);
      }
      setScene(parsed.data);
      stop();
      home((n) => n + 1);
      showError("");
    } catch (e) {
      showError(e instanceof Error ? e.message : "Could not read this scene.");
    }
  }

  return (
    <main
      onDragOver={(event) => event.preventDefault()}
      onDrop={(event) => {
        event.preventDefault();
        const file = event.dataTransfer.files[0];
        if (file) void open(file);
      }}
    >
      <header>
        <div className="brand">
          <svg viewBox="0 0 28 30" width="29" height="30" aria-hidden="true">
            <path d="M14 1 27 8 14 15 1 8Z" fill="#56e0b9"/>
            <path d="M1 11 12.5 17V29L1 22.5Z" fill="#248f7d"/>
            <path d="M27 11 15.5 17V29L27 22.5Z" fill="#34c0a3"/>
          </svg>
          R3F <span>ENGINE</span>
        </div>
        <strong>{scene.name}</strong>
        <nav>
          <input type="file" ref={input} hidden accept=".json" onChange={(event) => {
            const file = event.currentTarget.files?.[0];
            if (file) void open(file);
            event.currentTarget.value = "";
          }} />
          <button onClick={() => input.current?.click()}>Open scene</button>
          <button onClick={() => home((n) => n + 1)}>Home</button>
          <button className="play" onClick={() => play(!playing)}>{playing ? "Pause" : "Play"}</button>
          <button onClick={stop}>Stop</button>
        </nav>
      </header>
      {error && <aside role="alert">{error} <button onClick={() => showError("")}>Dismiss</button></aside>}
      <section aria-label="3D viewport">
        <Canvas shadows dpr={[1, 1.5]} camera={{ near: 0.03, far: 3000 }}>
          <StageLight settings={scene.lighting} />
          <Camera reset={camera} shot={scene.shot_camera} />
          <gridHelper args={[100, 100, "#7590a6", "#647e98"]} position-y={-0.68} />
          <Suspense fallback={null}>
            <Physics key={revision} paused={!playing} timeStep={1 / 60} gravity={[0, -9.81, 0]}>
              {scene.objects.map((o, index) => <Body object={o} key={index} />)}
            </Physics>
          </Suspense>
          <EffectComposer multisampling={2}>
            <Vignette offset={0.28} darkness={0.52} />
            {scene.lighting && <ToneMapping mode={
              scene.lighting.tone_mapping === "aces" ? ToneMappingMode.ACES_FILMIC
                : scene.lighting.tone_mapping === "neutral" ? ToneMappingMode.NEUTRAL : ToneMappingMode.LINEAR
            } />}
          </EffectComposer>
        </Canvas>
      </section>
      <footer>
        <b>{playing ? "Playing" : "Preview"} · {scene.objects.length} objects</b>
        <span>Drag to orbit · Right drag to pan · Scroll to zoom</span>
        <span>Drop a scene JSON here</span>
      </footer>
    </main>
  );
}

createRoot(document.getElementById("root")!).render(<Preview />);
