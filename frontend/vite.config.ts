import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

const websocketProxy = {
  '/ws': {
    target: 'ws://localhost:8080',
    ws: true,
  },
}

export default defineConfig({
  plugins: [react()],
  server: { proxy: websocketProxy },
  preview: { proxy: websocketProxy },
})
