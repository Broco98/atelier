import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  // Tauri가 이 주소를 연다. 다른 port로 옮겨 가면 빈 창이 뜬다.
  server: { port: 1420, strictPort: true },
});
