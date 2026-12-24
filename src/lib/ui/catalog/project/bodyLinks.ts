import { openExternal } from '#lib/ui/externalLink.svelte.ts';

export function openBodyLink(e: MouseEvent) {
	const a = (e.target as HTMLElement).closest('a');
	if (!a) return;
	e.preventDefault();
	const href = a.getAttribute('href') ?? '';
	if (/^https?:\/\//.test(href)) openExternal(href);
}
