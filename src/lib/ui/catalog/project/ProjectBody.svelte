<script lang="ts">
	import { openBodyLink } from './bodyLinks';

	let { html }: { html: string } = $props();
</script>

	<article class="body ui-glass" role="presentation" onclick={openBodyLink}>
		{@html html}
	</article>

<style>
	.body {
		padding: 18px 20px;
		overflow: hidden;
		border-radius: var(--ui-radius-lg);
		color: var(--ui-text);
		font-size: 14px;
		line-height: 1.6;
		overflow-wrap: anywhere;
	}

	.body :global(h1),
	.body :global(h2),
	.body :global(h3),
	.body :global(h4) {
		margin: 1.1em 0 0.5em;
		color: var(--ui-text-strong);
		line-height: 1.3;
	}

	.body :global(h1) {
		font-size: 20px;
	}

	.body :global(h2) {
		font-size: 18px;
	}

	.body :global(h3) {
		font-size: 16px;
	}

	.body :global(:first-child) {
		margin-top: 0;
	}

	.body :global(p) {
		margin: 0 0 0.8em;
	}

	.body :global(a) {
		color: var(--ui-accent);
		text-decoration: none;
		cursor: pointer;
	}

	.body :global(a:hover) {
		text-decoration: underline;
	}

	.body :global(img) {
		max-width: 100%;
		height: auto;
		border-radius: 8px;
	}

	.body :global(ul),
	.body :global(ol) {
		margin: 0 0 0.8em;
		padding-left: 1.4em;
	}

	.body :global(code) {
		padding: 1px 5px;
		border-radius: 5px;
		background: var(--ui-field);
		font-size: 0.92em;
	}

	.body :global(pre) {
		padding: 10px 12px;
		overflow-x: auto;
		border-radius: 8px;
		background: var(--ui-field);
	}

	.body :global(pre code) {
		padding: 0;
		background: transparent;
	}

	.body :global(blockquote) {
		margin: 0 0 0.8em;
		padding: 4px 12px;
		border-radius: 8px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
	}

	.body :global(table) {
		display: block;
		max-width: 100%;
		overflow-x: auto;
		border-collapse: collapse;
		margin-bottom: 0.8em;
	}

	.body :global(th),
	.body :global(td) {
		padding: 5px 10px;
		background: var(--ui-field);
	}

	.body :global(hr) {
		height: 0;
		margin: 1em 0;
		border: 0;
	}

	.body :global(iframe) {
		display: none;
	}
</style>
