import * as _pkg from "@react-three/rapier";
export type TypeNamespace = typeof import("@react-three/rapier");

export const runtime = {
  "AnyCollider": (_pkg as any)["AnyCollider"],
  "BallCollider": (_pkg as any)["BallCollider"],
  "CapsuleCollider": (_pkg as any)["CapsuleCollider"],
  "CoefficientCombineRule": (_pkg as any)["CoefficientCombineRule"],
  "ConeCollider": (_pkg as any)["ConeCollider"],
  "ConvexHullCollider": (_pkg as any)["ConvexHullCollider"],
  "CuboidCollider": (_pkg as any)["CuboidCollider"],
  "CylinderCollider": (_pkg as any)["CylinderCollider"],
  "HeightfieldCollider": (_pkg as any)["HeightfieldCollider"],
  "InstancedRigidBodies": (_pkg as any)["InstancedRigidBodies"],
  "MeshCollider": (_pkg as any)["MeshCollider"],
  "Physics": (_pkg as any)["Physics"],
  "RapierCollider": (_pkg as any)["RapierCollider"],
  "RapierRigidBody": (_pkg as any)["RapierRigidBody"],
  "RigidBody": (_pkg as any)["RigidBody"],
  "RoundConeCollider": (_pkg as any)["RoundConeCollider"],
  "RoundCuboidCollider": (_pkg as any)["RoundCuboidCollider"],
  "RoundCylinderCollider": (_pkg as any)["RoundCylinderCollider"],
  "TrimeshCollider": (_pkg as any)["TrimeshCollider"],
  "euler": (_pkg as any)["euler"],
  "interactionGroups": (_pkg as any)["interactionGroups"],
  "quat": (_pkg as any)["quat"],
  "useAfterPhysicsStep": (_pkg as any)["useAfterPhysicsStep"],
  "useBeforePhysicsStep": (_pkg as any)["useBeforePhysicsStep"],
  "useFilterContactPair": (_pkg as any)["useFilterContactPair"],
  "useFilterIntersectionPair": (_pkg as any)["useFilterIntersectionPair"],
  "useFixedJoint": (_pkg as any)["useFixedJoint"],
  "useImpulseJoint": (_pkg as any)["useImpulseJoint"],
  "usePrismaticJoint": (_pkg as any)["usePrismaticJoint"],
  "useRapier": (_pkg as any)["useRapier"],
  "useRevoluteJoint": (_pkg as any)["useRevoluteJoint"],
  "useRopeJoint": (_pkg as any)["useRopeJoint"],
  "useSphericalJoint": (_pkg as any)["useSphericalJoint"],
  "useSpringJoint": (_pkg as any)["useSpringJoint"],
  "vec3": (_pkg as any)["vec3"],
} as const;
export type RuntimeName = keyof typeof runtime;
export const runtimeNames = Object.keys(runtime) as RuntimeName[];
export const runtimeCount = 35;
export const typeCount = 67;
export const typeNames = [] as const;
