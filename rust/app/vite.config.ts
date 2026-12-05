import { defineConfig } from "vite";
import solid from "vite-plugin-solid";

// O Tauri abre a porta fixa 5173 em desenvolvimento.
export default defineConfig({
  plugins: [solid()],
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  build: { target: "es2022", outDir: "dist", emptyOutDir: true },
});
