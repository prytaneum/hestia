import { fileURLToPath, URL } from 'node:url';

import { paraglideVitePlugin } from '@inlang/paraglide-js';
import tailwindcss from '@tailwindcss/vite';
import { devtools } from '@tanstack/devtools-vite';
import { tanstackRouter } from '@tanstack/router-plugin/vite';

import viteReact from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

import { acyclicChunks } from './build/acyclic-chunks.ts';
import { devCsp } from './build/dev-csp.ts';
import { requestLog } from './build/request-log.ts';

const host = process.env.TAURI_DEV_HOST;

const SEP = '[\\\\/]';
const pkg = (...names: string[]) => {
  const alt = names.join('|').replaceAll('.', '\\.').replaceAll('/', SEP);
  return new RegExp(`${SEP}node_modules${SEP}(?:${alt})(?:${SEP}|$)`);
};

const config = defineConfig({
  plugins: [
    devtools(),
    paraglideVitePlugin({
      project: './project.inlang',
      outdir: './src/paraglide',
      strategy: ['localStorage', 'baseLocale'],
      outputStructure: 'locale-modules',
    }),
    tanstackRouter({ target: 'react', autoCodeSplitting: true }),
    viteReact(),
    tailwindcss(),
    acyclicChunks(),
    requestLog(),
  ],

  build: {
    rolldownOptions: {
      // Feature modules must stay free of import-time side effects: otherwise
      // every `index.ts` import loads the whole feature at startup.
      treeshake: {
        moduleSideEffects: [
          { test: /[\\/]src[\\/]features[\\/]/, sideEffects: false },
        ],
      },
      input: {
        main: fileURLToPath(new URL('./index.html', import.meta.url)),
        splashscreen: fileURLToPath(
          new URL('./splashscreen.html', import.meta.url),
        ),
      },
      output: {
        codeSplitting: {
          groups: [
            { name: 'react', test: pkg('react', 'react-dom', 'scheduler') },
            {
              name: 'charts',
              test: pkg(
                'recharts',
                'victory-vendor',
                'd3-[a-z]+',
                'internmap',
                'decimal.js-light',
                '@reduxjs/toolkit',
                'redux(-thunk)?',
                'react-redux',
                'reselect',
                'immer',
              ),
            },
            {
              name: 'motion',
              test: pkg('motion(-dom|-utils)?', 'framer-motion'),
            },
            {
              name: 'base-ui',
              test: pkg('@base-ui/[a-z]+', '@floating-ui/[a-z-]+'),
            },
            { name: 'three-core', test: pkg('three/build/three.core.js') },
            { name: 'three', test: pkg('three/build/three.module.js') },
          ],
        },
      },
    },
  },

  // A string `find` matches only itself or `find + '/'` in the dev server, so
  // it never carries its own trailing slash. Mirrors the tsconfig paths.
  resolve: {
    dedupe: ['@remote-dom/core'],
    alias: [
      {
        find: '@hestia/ui',
        replacement: fileURLToPath(
          new URL('../packages/ui/src', import.meta.url),
        ),
      },
      {
        find: '@/assets',
        replacement: fileURLToPath(new URL('./assets', import.meta.url)),
      },
      {
        find: '@',
        replacement: fileURLToPath(new URL('./src', import.meta.url)),
      },
      {
        find: '#',
        replacement: fileURLToPath(new URL('./src', import.meta.url)),
      },
    ],
  },

  test: {
    environment: 'jsdom',
    setupFiles: ['./tests/setup.ts'],
    restoreMocks: true,
  },

  // Tauri expects a fixed port (tauri.conf.json `devUrl`) and its own console.
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    headers: { 'Content-Security-Policy': devCsp() },
    hmr: host ? { protocol: 'ws', host, port: 1421 } : undefined,
  },
});

export default config;
