# Composer Suite compatibility lab

This intentionally separate install is for checking older packages from the [Composer Suite](https://github.com/hmans/composer-suite). It uses React 18, React Three Fiber 8, and Three r144 because audio-composer 0.0.2 requires that Three minor line. It is not part of the R3F Engine web bundle or native EXE; do not import across the boundary.

From the repo root:

```powershell
npm --prefix labs/composer-suite ci --ignore-scripts
npm --prefix labs/composer-suite run check
```

The check covers package versions, generated GLSL, a roughness module, and a particle-buffer update. Passing installation does not mean every camera, input, UI, audio, or render feature was integrated into the engine. Treat the historical canary packages as reference only and do not deploy this legacy sandbox.
