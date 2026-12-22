import { defineConfig } from "vite";

export default defineConfig({
  server: { fs: { allow: [".", "../scenes"] } },
  define: {
    global: "globalThis",
  },
  resolve: {
    alias: {
      // some deps expect node globals
    },
  },
  optimizeDeps: {
    include: ["@react-three/gltfjsx"],
  },
});
