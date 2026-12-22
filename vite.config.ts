import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  base: './',
  plugins: [react()],
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    sourcemap: false,
    chunkSizeWarningLimit: 1200,
  },
  server: {
    port: 5173,
    strictPort: true,
    watch: {
      ignored: ['**/_userdata/**', '**/_cache/**', '**/_runtime/**', '**/saves/**', '**/release/**'],
    },
  },
});
