import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';
import { paraglideVitePlugin } from '@inlang/paraglide-js';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vitest/config';
import { playwright } from '@vitest/browser-playwright';
import { sveltekit } from '@sveltejs/kit/vite';

const host = typeof process !== 'undefined' ? process.env?.TAURI_DEV_HOST : undefined;
// A second development instance needs its own port
const port = Number(process.env.RUSTY_SHED_DEV_PORT || 1420);

/**
 * After a restart of the dev server, a webview with cached modules can ask for the styles of a
 * component before the component itself. The Svelte plugin has no styles to give until it compiles
 * the component, and Tailwind then fails on its source. This compiles the component first.
 *
 * @returns {import('vite').Plugin}
 */
function compileComponentBeforeStyles() {
  return {
    name: 'rusty-shed:compile-component-before-styles',
    apply: 'serve',
    enforce: 'pre',
    load: {
      filter: { id: /\.svelte\?.*\bsvelte&type=style\b/ },
      async handler(id) {
        if (this.environment.mode === 'dev') {
          // Vite keeps the result, so this compiles a component only once
          await this.environment.transformRequest(id.slice(0, id.indexOf('?')));
        }
        // The Svelte plugin loads the styles
        return null;
      }
    }
  };
}

// https://vite.dev/config/
export default defineConfig({
  plugins: [
    compileComponentBeforeStyles(),
    paraglideVitePlugin({
      project: './project.inlang',
      outdir: './src/lib/paraglide',
      outputStructure: 'locale-modules'
    }),
    tailwindcss(),
    sveltekit({
      preprocess: vitePreprocess(),
      adapter: adapter({ fallback: 'index.html' })
    })
  ],

  // Optimize bundle size and loading
  build: {
    rolldownOptions: {
      external: ['@vinejs/vine'],
      output: {
        // Split large icon library into separate chunk
        manualChunks: (id) => (id.includes('@lucide/svelte') ? 'lucide' : undefined)
      }
    },
    // Reduce chunk size warning threshold
    chunkSizeWarningLimit: 600
  },

  resolve: {
    // Enable native TypeScript path resolution (new in Vite 8, replaces third-party tsconfigPaths plugins)
    tsconfigPaths: true
  },

  // Vite options tailored for Tauri development and only applied in  or
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: 'ws',
          host,
          port: 1421
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ['**/src-tauri/**']
    }
  },

  test: {
    expect: { requireAssertions: true },
    execArgv: ['--no-experimental-webstorage'],

    projects: [
      {
        extends: './vite.config.js',

        test: {
          name: 'client',

          browser: {
            enabled: true,
            provider: playwright(),
            instances: [{ browser: 'chromium', headless: true }]
          },

          include: ['src/**/*.svelte.{test,spec}.{js,ts}'],
          exclude: ['src/lib/server/**']
        }
      },

      {
        extends: './vite.config.js',

        test: {
          name: 'server',
          environment: 'node',
          include: ['src/**/*.{test,spec}.{js,ts}'],
          exclude: ['src/**/*.svelte.{test,spec}.{js,ts}']
        }
      }
    ]
  }
});
