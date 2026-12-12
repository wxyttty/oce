import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

const backend = process.env.OCE_BACKEND || "http://127.0.0.1:8986";

export default defineConfig({
  root: "site",
  plugins: [vue()],
  server: {
    proxy: {
      "/health": { target: backend, changeOrigin: true },
      "/version": { target: backend, changeOrigin: true },
      "/find-missing": { target: backend, changeOrigin: true },
      "/batch-upload": { target: backend, changeOrigin: true },
      "/checkpoint-blobs": { target: backend, changeOrigin: true },
      "/agents": { target: backend, changeOrigin: true },
      "/admin/api": { target: backend, changeOrigin: true, rewrite: (path) => path.replace(/^\/admin\/api/, "/admin") },
    },
  },
  // GitHub Pages serves project sites from /<repository>/.
  base: process.env.VITE_BASE_PATH || "/admin/ui/",
  build: {
    outDir: "../dist",
    emptyOutDir: true,
  },
});
