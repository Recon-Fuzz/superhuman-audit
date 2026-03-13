import { defineConfig, loadEnv } from 'vite';
import wasm from 'vite-plugin-wasm';

export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, process.cwd(), '');
  const bugsUrl = env.VITE_SIMILAR_BUGS_URL || '';
  const bugsTarget = bugsUrl ? bugsUrl.replace(/\/api\/v1\/similar-bugs$/, '') : 'http://localhost:8080';

  return {
  plugins: [wasm()],
  build: {
    target: 'esnext',
  },
  server: {
    headers: {
      'Cross-Origin-Opener-Policy': 'same-origin',
      'Cross-Origin-Embedder-Policy': 'credentialless',
    },
    fs: {
      allow: ['..', '../../recon-fuzzer/browser-fuzzer/pkg'],
    },
    proxy: {
      '/api/similar-bugs': {
        target: bugsTarget,
        changeOrigin: true,
        rewrite: (path) => path.replace(/^\/api\/similar-bugs/, '/api/v1/similar-bugs'),
      },
    },
  },
  worker: {
    format: 'es',
    plugins: () => [wasm()],
  },
  optimizeDeps: {
    exclude: ['solc-ast-rs', 'recon-fuzzer-wasm'],
  },
};
});
