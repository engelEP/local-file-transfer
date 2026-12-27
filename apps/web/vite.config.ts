import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vitest/config'

const BACKEND_URL = 'http://localhost:8787'

export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: {
    host: true,
    // `Host` must be preserved: the backend compares it with `Origin`.
    proxy: { '/api': { target: BACKEND_URL, changeOrigin: false } },
  },
})
