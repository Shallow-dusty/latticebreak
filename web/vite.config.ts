import { defineConfig } from "vite";

// Relative base (`./`) ensures itch.io HTML5 ZIP embeds load WASM & assets without absolute-path errors.
export default defineConfig({
  base: "./",
  build: {
    outDir: "dist",
    assetsInlineLimit: 0,
    target: "es2022",
  },
  server: {
    port: 5173,
    strictPort: true,
  },
});
