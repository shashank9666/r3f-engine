import { Component, useRef, type ReactNode, type RefObject } from "react";
import { useFrame } from "@react-three/fiber";
import { Html } from "@react-three/drei";
import { Color, Group, Mesh, type Object3D } from "three";

export class CellErrorBoundary extends Component<
  { children: ReactNode; name: string; inCanvas?: boolean },
  { error: string | null }
> {
  state = { error: null as string | null };
  static getDerivedStateFromError(error: unknown) {
    return { error: error instanceof Error ? error.message : String(error) };
  }
  render() {
    if (this.state.error) {
      const message = <div className="drei-lab__cell-error" role="status" title={this.state.error}>
        <strong>{this.props.name}</strong>
        <span>Preview unavailable</span>
      </div>;
      // A Fiber canvas cannot render DOM tags directly, even from an error boundary.
      return this.props.inCanvas ? <Html center>{message}</Html> : message;
    }
    return this.props.children;
  }
}

/** Shared per-cell lighting so every 3D demo reads clearly. */
export function CellLight({ tint = "#f0953c" }: { tint?: string }) {
  return <>
    <ambientLight intensity={0.7} />
    <directionalLight position={[3, 4, 3]} intensity={2.1} color="#fff4e6" />
    <pointLight position={[-3, 1, -2]} intensity={1.2} color={tint} />
  </>;
}

/** Small rotating rig for primitive/material demos. */
export function Spin({ children, speed = 0.45, float = false }: {
  children: ReactNode; speed?: number; float?: boolean;
}) {
  const group = useRef<Group>(null);
  useFrame((state, delta) => {
    if (!group.current) return;
    group.current.rotation.y += delta * speed;
    if (float) group.current.position.y = Math.sin(state.clock.elapsedTime * 1.2) * 0.12;
  });
  return <group ref={group}>{children}</group>;
}

export function demoColor(seed: number) {
  return new Color().setHSL((seed * 0.137) % 1, 0.58, 0.62);
}

export function useDemoRef<T extends Object3D = Mesh>(): RefObject<T | null> {
  return useRef<T>(null);
}

/** Awaitable microtask helper for async loader demos that must stay offline-safe. */
export function offlineUrl(data: string, mime = "image/svg+xml") {
  return `data:${mime};base64,${btoa(data)}`;
}
