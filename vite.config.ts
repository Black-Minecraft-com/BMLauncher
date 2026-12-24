import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import { sveltekit } from '@sveltejs/kit/vite';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';
import adapter from '@sveltejs/adapter-static';
import pkg from './package.json' with { type: 'json' };

const worktrees = fileURLToPath(new URL('./', import.meta.url)).replaceAll('\\', '/') + '.*/worktrees';

export default defineConfig({
	define: {
		__APP_VERSION__: JSON.stringify(pkg.version),
		__BUILD_TIME__: JSON.stringify(new Date().toISOString())
	},
	plugins: [
		sveltekit({
			preprocess: vitePreprocess(),
			paths: {
				base: '',
				relative: false
			},
			adapter: adapter({
				pages: 'build',
				assets: 'build',
				fallback: 'index.html',
				precompress: false,
				strict: false
			}),
			prerender: {
				handleHttpError: ({ path, message }) => {
					if (path === '/favicon.png') return;
					throw new Error(message);
				}
			}
		})
	],
	clearScreen: false,
	server: {
		port: 5173,
		strictPort: false,
		open: false,
		watch: {
			ignored: ['**/src-tauri/**', `${worktrees}/**`]
		}
	},
	build: {
		chunkSizeWarningLimit: 1000
	}
});
