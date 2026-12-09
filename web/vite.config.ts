import { existsSync } from "node:fs";
import { defineConfig } from "vite";

// Relative base (`./`) ensures itch.io HTML5 ZIP embeds load WASM & assets without absolute-path errors.
export default defineConfig({
  base: "./",
  define: {
    __HAS_TITLE_ART__: JSON.stringify(existsSync(new URL("./public/art/title-bg.webp", import.meta.url))),
  },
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
