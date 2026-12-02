import { defineConfig } from 'vite'

// Tauri mobile dev servers listen on the host Tauri gives (the device reaches the computer).
const host = process.env.TAURI_DEV_HOST

export default defineConfig({
  clearScreen: false,
  server: { port: 1420, strictPort: true, host: host || false }
})
