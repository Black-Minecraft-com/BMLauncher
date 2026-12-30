<script lang="ts">
	import { getContext, type Snippet } from 'svelte';

	let { title, hint, children }: { title?: string; hint?: string; children: Snippet } = $props();

	const page = getContext<(() => string) | undefined>('settings-page');
</script>

<section class="settings-group">
	{#if title && title !== page?.()}<h2 class="title">{title}</h2>{/if}
	{#if hint}<p class="hint">{hint}</p>{/if}
	{@render children()}
</section>

<style>
	.settings-group {
		padding: 6px 0 18px;
	}

	:global(.settings-group + .settings-group) {
		padding-top: 12px;
	}

	.title {
		margin: 0 0 4px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
	}

	.hint {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}
</style>
