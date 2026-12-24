<script lang="ts">
	import { fly } from 'svelte/transition';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '../PixelSays.svelte';
	import { downloads } from './downloads.svelte.ts';

	let { left, bottom }: { left: number; bottom: number } = $props();

	const SHOWN_MS = 14000;
	const still = matchMedia('(prefers-reduced-motion: reduce)').matches;

	$effect(() => {
		const id = setTimeout(() => (downloads.greeting = null), SHOWN_MS);
		return () => clearTimeout(id);
	});
</script>

<button type="button" class="hello" style:left="{left}px" style:bottom="{bottom}px" onclick={() => downloads.show(true)} transition:fly={{ x: -8, duration: still ? 0 : 180 }}>
	<PixelSays>{t(`crate.back.${downloads.greeting ?? 'going'}`)}</PixelSays>
</button>

<style>
	.hello {
		position: fixed;
		z-index: 39;
		width: min(360px, calc(100vw - 90px));
		padding: 0;
		border: 0;
		background: none;
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;
	}
</style>
