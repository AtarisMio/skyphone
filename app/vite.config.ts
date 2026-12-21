import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

const dirname = path.dirname(fileURLToPath(import.meta.url));
const tauriConfig = JSON.parse(
  fs.readFileSync(path.resolve(dirname, "src-tauri/tauri.conf.json"), "utf-8"),
) as { version: string };

export default defineConfig({
  root: path.resolve(dirname, "ui"),
  base: "./",
  plugins: [react()],
  define: {
    __SKYPHONE_VERSION__: JSON.stringify(tauriConfig.version),
  },
  resolve: {
    alias: {
      "@": path.resolve(dirname, "ui/src"),
    },
  },
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
  build: {
    outDir: path.resolve(dirname, "ui/dist"),
    emptyOutDir: true,
    target: "es2022",
    sourcemap: false,
    chunkSizeWarningLimit: 900,
  },
});
