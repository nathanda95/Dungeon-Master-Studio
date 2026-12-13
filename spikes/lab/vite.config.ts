import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vite'

export default defineConfig({
  server: { host: '127.0.0.1', port: 1420, strictPort: true },
  build: {
    rolldownOptions: {
      input: [
        fileURLToPath(new URL('./index.html', import.meta.url)),
        fileURLToPath(new URL('./player.html', import.meta.url)),
      ],
    },
  },
})
