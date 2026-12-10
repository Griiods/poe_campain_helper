import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";
import process from "node:process";

const host = process.env.TAURI_DEV_HOST;
const root = fileURLToPath(new URL(".", import.meta.url));

export default defineConfig(() => ({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  build: {
    rollupOptions: {
      input: {
        main: `${root}/index.html`,
        menu: `${root}/menu.html`,
        notes: `${root}/notes.html`,
      },
    },
  },
}));
