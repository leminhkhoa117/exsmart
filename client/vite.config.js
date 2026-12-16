import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import stylex from '@stylexjs/unplugin';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.dirname(fileURLToPath(import.meta.url));
const apiTarget = process.env.VITE_API_PROXY_TARGET || 'http://localhost:4000';

export default defineConfig({
  // StyleX phải đứng trước plugin-react (theo @stylexjs/unplugin): biến đổi
  // stylex.createStyles thành class atomic + CSS tách ra asset index.css.
  plugins: [stylex.vite(), react()],
  // @stylexjs/unplugin (dev) treo dep-scan của Vite 5: plugin transform lần
  // theo import graph trong lúc optimizer đang crawl. Tắt discovery và khai
  // báo trước các dep chính để optimizer không phải crawl import graph nữa.
  // Dep lạ nạp lazy vẫn được Vite phục vụ trực tiếp từ node_modules.
  optimizeDeps: {
    noDiscovery: true,
    include: [
      'react',
      'react-dom',
      'react-dom/client',
      'react-dom/server',
      'react/jsx-dev-runtime',
      'react-router-dom',
      '@tanstack/react-query',
      'axios',
      'clsx',
      'zod',
      'react-hook-form',
      '@hookform/resolvers',
      '@hookform/resolvers/zod',
      'react-markdown',
      'remark-gfm',
      'recharts',
      'gsap',
      '@gsap/react',
      'motion',
      'three',
      '@zxing/browser',
      '@sentry/react',
    ],
  },
  resolve: {
    alias: {
      '@': path.resolve(root, 'src'),
      '@shared': path.resolve(root, '../shared'),
    },
  },
  server: {
    host: true,
    port: 5173,
    fs: { allow: [root, path.resolve(root, '../shared')] },
    proxy: {
      '/api': {
        target: apiTarget,
        changeOrigin: true,
        // Dev proxy trả 500 rỗng khi API đang restart (node --watch), khiến UI
        // chỉ hiện "Request failed with status code 500" vô nghĩa.
        configure: (proxy) => {
          proxy.on('error', (error, _req, res) => {
            if (!res || typeof res.writeHead !== 'function' || res.headersSent) return;
            res.writeHead(502, { 'Content-Type': 'application/json; charset=utf-8' });
            res.end(
              JSON.stringify({
                error: {
                  code: 'API_UNREACHABLE',
                  message: `Không kết nối được API tại ${apiTarget}. Server có thể đang khởi động lại — thử lại sau vài giây.`,
                },
              }),
            );
          });
        },
      },
    },
  },
  build: {
    chunkSizeWarningLimit: 900,
    rollupOptions: {
      output: {
        manualChunks: {
          react: ['react', 'react-dom', 'react-router-dom'],
          charts: ['recharts'],
          query: ['@tanstack/react-query'],
          three: ['three'],
        },
      },
    },
  },
});
