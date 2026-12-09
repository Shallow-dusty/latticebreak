import { existsSync } from "node:fs";
import { defineConfig } from "vite";

// Relative base (`./`) ensures itch.io HTML5 ZIP embeds load WASM & assets without absolute-path errors.
export default defineConfig({
  base: "./",
  define: {
    __HAS_TITLE_ART__: JSON.stringify(existsSync(new URL("./public/art/title-bg.jpg", import.meta.url))),
    __CHASSIS_ART__: JSON.stringify([0, 1, 2].map((id) =>
      existsSync(new URL(`./public/art/chassis-${id}.jpg`, import.meta.url)))),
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
