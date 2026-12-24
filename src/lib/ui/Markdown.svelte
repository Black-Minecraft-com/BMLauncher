<script lang="ts">
	import { openExternal } from './externalLink.svelte';

	let { html }: { html: string } = $props();

	function onClick(e: MouseEvent) {
		const a = (e.target as HTMLElement).closest('a');
		if (!a) return;
		e.preventDefault();
		const href = a.getAttribute('href') ?? '';
		openExternal(href);
	}
</script>

<div class="md" role="presentation" onclick={onClick}>{@html html}</div>

<style>
	.md {
		color: var(--ui-text);
		font-size: 13px;
		line-height: 1.6;
		overflow-wrap: anywhere;
	}

	.md :global(h1),
	.md :global(h2),
	.md :global(h3),
	.md :global(h4),
	.md :global(h5) {
		margin: 0.9em 0 0.4em;
		color: var(--ui-text-strong);
		font-size: 14px;
		line-height: 1.3;
	}

	.md :global(h1) {
		font-size: 16px;
	}

	.md :global(h2) {
		font-size: 15px;
	}

	.md :global(:first-child) {
		margin-top: 0;
	}

	.md :global(:last-child) {
		margin-bottom: 0;
	}

	.md :global(p) {
		margin: 0 0 0.6em;
	}

	.md :global(a) {
		color: var(--ui-accent);
		text-decoration: none;
		cursor: pointer;
	}

	.md :global(a:hover) {
		text-decoration: underline;
	}

	.md :global(img) {
		max-width: 100%;
		height: auto;
		border-radius: 8px;
	}

	.md :global(ul),
	.md :global(ol) {
		margin: 0 0 0.6em;
		padding-left: 1.3em;
	}

	.md :global(li + li) {
		margin-top: 2px;
	}

	.md :global(code) {
		padding: 1px 5px;
		border-radius: 5px;
		background: var(--ui-field);
		font-size: 0.92em;
	}

	.md :global(pre) {
		padding: 8px 10px;
		overflow-x: auto;
		border-radius: 8px;
		background: var(--ui-field);
	}

	.md :global(pre code) {
		padding: 0;
		background: transparent;
	}

	.md :global(blockquote) {
		margin: 0 0 0.6em;
		padding: 4px 12px;
		border-radius: 8px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
	}

	.md :global(table) {
		display: block;
		max-width: 100%;
		margin-bottom: 0.6em;
		overflow-x: auto;
		border-collapse: collapse;
	}

	.md :global(th),
	.md :global(td) {
		padding: 4px 8px;
		background: var(--ui-field);
	}

	.md :global(hr) {
		height: 0;
		margin: 0.8em 0;
		border: 0;
	}

	.md :global(iframe) {
		display: none;
	}
</style>
