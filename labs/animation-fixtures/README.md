# R3F animation QA fixtures

From the repository root, run:

    node labs/animation-fixtures/build-fixtures.mjs

This generates original synthetic samples in the ignored target/animation-fixtures directory. Pass a directory argument to override that location. Set R3F_BLENDER_EXE to select the Blender executable; on the current Windows workstation, the default is Blender 5.3. The FBX fixture uses a real background Blender export. No source artwork is fetched.

- animated.glb and animated.gltf: the detached triangle moves one unit on X during a one-second embedded clip. The textual glTF uses a base64 buffer, so there are no sidecars.
- animated.fbx: Blender cube with an embedded location clip. The FBX unit scale is not the same as the glTF fixtures; validate that the transform changes rather than comparing raw coordinates.
- rigged.glb and rigged.gltf: a skinned mesh attached to three real joints. Arm_Joint rotates 90 degrees around Z in one second. At 0.5 seconds its quaternion is approximately [0, 0, 0.382683, 0.923880].
- avatar.vrm and motion.vrma: minimal VRM 1.0 humanoid with colored markers and a one-second normalized leftUpperArm rotation. After creating the VRM animation clip, advancing the mixer, and updating the avatar, the raw arm quaternion matches that same half-frame quaternion. The avatar markers intentionally use rigid attachment to the torso and arm rather than character skinning.

The fixtures are synthetic validation inputs, not intended as production characters or animation examples.

The Blender step also writes `rigged.fbx`: a three-bone armature and a cube weighted to its tip, for testing limb placement independently of clip playback.
