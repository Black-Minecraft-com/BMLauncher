import { languageReady } from '#lib/i18n/index.svelte.ts';

export const ssr = false;

export const load = async () => {
	await languageReady;
};
