import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  base: './',
  plugins: [react()],
  optimizeDeps: {
    include: ['react', 'react-dom', 'three', 'lucide-react', 'topojson-client', 'earcut'],
  },
  build: {
    target: 'es2022',
    minify: 'esbuild',
    cssMinify: 'esbuild',
    outDir: 'dist',
    emptyOutDir: true,
    sourcemap: false,
    chunkSizeWarningLimit: 1200,
    rollupOptions: {
      output: {
        manualChunks(id) {
          const normalized = id.replace(/\\/g, '/');
          if (normalized.includes('/src/data/admin1.json')) {
            return 'data-admin1';
          }
          if (normalized.includes('/node_modules/three/')) {
            return 'vendor-three';
          }
          if (normalized.includes('/node_modules/lucide-react/')) {
            return 'vendor-icons';
          }
          if (
            normalized.includes('/node_modules/world-atlas/') ||
            normalized.includes('/node_modules/topojson-client/') ||
            normalized.includes('/node_modules/earcut/')
          ) {
            return 'vendor-geo';
          }
          if (
            normalized.includes('/node_modules/react/') ||
            normalized.includes('/node_modules/react-dom/') ||
            normalized.includes('/node_modules/scheduler/')
          ) {
            return 'vendor-react';
          }
          return undefined;
        },
      },
    },
  },
  server: {
    port: 5173,
    strictPort: true,
    watch: {
      ignored: ['**/_userdata/**', '**/_cache/**', '**/_runtime/**', '**/saves/**', '**/release/**'],
    },
  },
});
