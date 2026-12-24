<script lang="ts">
	import { PawPrint } from '@lucide/svelte';
	import type { Snippet } from 'svelte';
	import Pixel from './about/Pixel.svelte';
	import { tilted } from './tilt';

	let { children, cat = false }: { children: Snippet; cat?: boolean } = $props();
</script>

<div class="pixel" class:pixel--cat={cat} use:tilted={cat ? 0 : 0.7}>
	{#if cat}
		<span class="pixel__cat"><Pixel size={76} follow pet /></span>
	{:else}
		<span class="pixel__face" aria-hidden="true"><PawPrint size={17} /></span>
	{/if}
	<div class="pixel__bubble" use:tilted={cat ? 2.2 : 0}>{@render children()}</div>
</div>

<style>
	.pixel {
		display: flex;
		align-items: center;
		gap: 10px;
		margin: 5px 6px 6px 3px;
		padding: 9px 15px 9px 9px;
		border: 2px solid color-mix(in srgb, var(--ui-accent) 75%, transparent);
		border-radius: 16px;
		background: var(--ui-pixel-card);
		box-shadow: var(--drop, 4px) 4px 0 var(--ui-ink);
		transform: rotate(var(--tilt, -0.35deg));
	}

	.pixel__face {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		border: 2px solid var(--ui-ink);
		border-radius: 50%;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
		transform: rotate(calc(var(--tilt, -0.7deg) * -11));
	}

	.pixel__bubble {
		flex: 1;
		min-width: 0;
		color: var(--ui-text);
		font-size: 13px;
		line-height: 1.5;
	}

	.pixel--cat {
		align-items: flex-end;
		gap: 16px;
		margin: 0 5px 4px 0;
		padding: 0;
		border: 0;
		background: none;
		box-shadow: none;
		transform: none;
	}

	.pixel__cat {
		display: flex;
		flex-shrink: 0;
	}

	.pixel__cat :global(.bubble) {
		top: 82%;
		bottom: auto;
		left: 55%;
	}

	.pixel--cat .pixel__bubble {
		position: relative;
		flex: 0 1 auto;
		align-self: center;
		padding: 11px 18px 12px;
		border: 2.5px solid var(--ui-ink);
		border-radius: 16px;
		background: var(--ui-accent);
		box-shadow: var(--drop, 4px) 4px 0 var(--ui-ink);
		color: var(--ui-on-accent);
		font-size: 14px;
		font-weight: 700;
		transform: rotate(var(--tilt, -1.2deg));
	}

	.pixel--cat .pixel__bubble::before {
		content: '';
		position: absolute;
		top: 50%;
		left: -9px;
		width: 12px;
		height: 12px;
		margin-top: -6px;
		border-bottom: 2.5px solid var(--ui-ink);
		border-left: 2.5px solid var(--ui-ink);
		background: var(--ui-accent);
		transform: rotate(45deg);
	}
</style>
