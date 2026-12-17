import { Suspense, useEffect, useMemo, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { Canvas, useThree } from "@react-three/fiber";
import { Physics, RigidBody, BallCollider, CuboidCollider, ConvexHullCollider } from "@react-three/rapier";
import { BufferGeometry, Float32BufferAttribute, Color, MathUtils, PerspectiveCamera, Vector3 } from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { ScenePostEffects } from "./PostEffects";
import example from "../../scenes/drop-yard.json";
import { materialSurface, schema, type SceneObject, type Scene } from "./scene";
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
  const background = new Color("#576f86").multiplyScalar(brightness);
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

// Mirrors native mesh_ops::sphere_octant_mesh: authored center-of-mass pivot,
// radial outer normals, and three flat quarter-disc caps.
function octantMesh(size: SceneObject["size"], sign: number) {
  const n = 16;
  const positions: number[] = [];
  const normals: number[] = [];
  const ring = (i: number, j: number) => {
    const a = i * Math.PI / (2 * n);
    const b = j * Math.PI / (2 * n);
    return new Vector3(j === n ? 0 : Math.sin(a) * Math.cos(b), i === n ? 0 : Math.cos(a),
      Math.sin(a) * Math.sin(b));
  };
  const scale = new Vector3(sign * size[0], size[1], size[2]);
  const normalScale = new Vector3(sign / size[0], 1 / size[1], 1 / size[2]);
  const emit = (a: Vector3, b: Vector3, c: Vector3, hard?: Vector3) => {
    const points = [a, b, c];
    const p = points.map(v => v.clone().multiplyScalar(0.5).addScalar(-0.1875).multiply(scale));
    const normalsHere = points.map(v => (hard ?? v).clone().multiply(normalScale).normalize());
    const cross = p[1].clone().sub(p[0]).cross(p[2].clone().sub(p[0]));
    if (cross.lengthSq() === 0) return;
    const order = cross.dot(normalsHere[0]) < 0 ? [0, 2, 1] : [0, 1, 2];
    for (const i of order) {
      positions.push(...p[i].toArray());
      normals.push(...normalsHere[i].toArray());
    }
  };
  const origin = new Vector3();
  const negX = new Vector3(-1, 0, 0), negY = new Vector3(0, -1, 0), negZ = new Vector3(0, 0, -1);
  for (let i = 0; i < n; i++) {
    for (let j = 0; j < n; j++) {
      const a = ring(i,j), b = ring(i+1,j), c = ring(i+1,j+1), d = ring(i,j+1);
      emit(a,b,c);
      emit(a,c,d);
    }
    emit(origin, ring(i,n), ring(i+1,n), negX);
    emit(origin, ring(n,i), ring(n,i+1), negY);
    emit(origin, ring(i,0), ring(i+1,0), negZ);
  }
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(positions, 3));
  geometry.setAttribute("normal", new Float32BufferAttribute(normals, 3));
  return { geometry, hull: new Float32Array(positions) };
}

function Body({ object }: { object: SceneObject }) {
  const [x, y, z] = object.size;
  const [rx, ry, rz] = object.rotation.map(MathUtils.degToRad);
  const [r, g, b] = object.color;
  const mat = object.material && materialSurface(object.material, object.color);
  const color = mat ? new Color().setRGB(...mat.color) : new Color((r << 16) | (g << 8) | b);
  const sphere = object.shape === "sphere";
  const sign = object.shape === "sphere_octant" ? 1 : object.shape === "sphere_octant_mirrored" ? -1 : 0;
  const shard = useMemo(() => sign ? octantMesh([x, y, z], sign) : null, [sign, x, y, z]);
  useEffect(() => () => { shard?.geometry.dispose(); }, [shard]);
  const contact = { friction: object.friction, restitution: object.restitution };
  if (object.volume) {
    if (object.volume.kind !== "blocking") return null;
    return <RigidBody type="fixed" position={object.position} rotation={[rx,ry,rz]} colliders={false}>
      <CuboidCollider args={[x / 2,y / 2,z / 2]} {...contact} />
    </RigidBody>;
  }
  return (
    <RigidBody
      type={object.dynamic ? "dynamic" : "fixed"}
      position={object.position}
      rotation={[rx, ry, rz]}
      ccd={object.dynamic}
      colliders={false}
    >
      {object.collision_shape === "box_bounds" && sign
        ? <CuboidCollider args={[x / 4, y / 4, z / 4]} position={[sign * x / 16, y / 16, z / 16]} {...contact} />
        : object.collision_shape === "box_bounds"
        ? <CuboidCollider args={[x / 2, y / 2, z / 2]} {...contact} />
        : shard
        ? <ConvexHullCollider args={[shard.hull]} {...contact} />
        : sphere ? <BallCollider args={[x / 2]} {...contact} />
        : <CuboidCollider args={[x / 2, y / 2, z / 2]} {...contact} />}
      <mesh castShadow receiveShadow>
        {shard
          ? <primitive object={shard.geometry} attach="geometry" />
          : sphere ? <sphereGeometry args={[x / 2, 48, 32]} />
          : <boxGeometry args={object.size} />}
        <meshStandardMaterial color={color} roughness={mat?.roughness ?? 0.46}
          metalness={mat?.metallic ?? 0} emissive={mat ? new Color().setRGB(...mat.emission) : undefined} />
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
        {(scene.blueprints || scene.objects.some((o) => o.volume && o.volume.kind !== "blocking")) && <small>Blueprints and volume effects run in the native editor only.</small>}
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
            <Physics key={revision} paused={!playing} timeStep={1 / 60} gravity={[0, scene.gravity_y ?? -9.81, 0]}>
              {scene.objects.map((o, index) => <Body object={o} key={index} />)}
            </Physics>
          </Suspense>
          <ScenePostEffects lighting={scene.lighting} />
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
