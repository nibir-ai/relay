import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";

export default defineConfig({
  base: "./",
  plugins: [react()],
  test: { pool: "vmThreads", environment: "jsdom", setupFiles: ["./src/test-setup.ts"] },
});
