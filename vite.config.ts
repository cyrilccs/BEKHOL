import { defineConfig } from "vite";
import { resolve } from "node:path";

// Trois pages légères : la lumière, le rappel, la fenêtre principale.
export default defineConfig({
  clearScreen: false,
  // Ne pas surveiller la compilation Rust (fichiers verrouillés sous Windows).
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
  build: {
    target: "es2022",
    rollupOptions: {
      input: {
        light: resolve(__dirname, "light.html"),
        reminder: resolve(__dirname, "reminder.html"),
        main: resolve(__dirname, "main.html"),
      },
    },
  },
});
