import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

export default defineConfig({
  plugins: [svelte()],
  build: {
    outDir: '../dist',     // Output build to ../dist
    emptyOutDir: true      // Clear dist before each build
  }
})
