import { readFileSync } from 'node:fs'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

const backendManifest = readFileSync(new URL('../backend/Cargo.toml', import.meta.url), 'utf8')
const appVersion = backendManifest.match(/^version\s*=\s*"([^"]+)"/m)?.[1]

if (!appVersion) {
  throw new Error('Could not read the app version from backend/Cargo.toml')
}

const websocketProxy = {
  '/ws': {
    target: 'ws://localhost:8080',
    ws: true,
  },
}

export default defineConfig({
  plugins: [react()],
  define: {
    __APP_VERSION__: JSON.stringify(appVersion),
  },
  server: { proxy: websocketProxy },
  preview: { proxy: websocketProxy },
})
