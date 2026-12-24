<script lang="ts">
	import type { CatalogSource } from './catalogSource.svelte.ts';

	let { source, size = 18 }: { source: CatalogSource; size?: number } = $props();
</script>

<svg class="logo" width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
	{#if source === 'modrinth'}
		<path
			d="M12 2.5a9.5 9.5 0 1 0 9.2 11.9"
			fill="none"
			stroke="currentColor"
			stroke-width="2.4"
			stroke-linecap="round"
		/>
		<path
			d="M12 7.2a4.8 4.8 0 1 0 4.6 6.2"
			fill="none"
			stroke="currentColor"
			stroke-width="2.4"
			stroke-linecap="round"
		/>
		<path d="M9.4 14.6 21.3 4.2" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" />
	{:else}
		<path
			d="M2.5 6.5h13.2c.4 2.6 2.4 4.3 5.8 4.3v2.1c-2.8.2-4.6 1.5-5.2 3.6h-7.6c-.5-2.1-2-3.4-4.3-3.7v-2.2c-1.2-.4-1.9-1.4-1.9-2.6z"
			fill="currentColor"
		/>
		<rect x="6.6" y="17.6" width="10.6" height="2.4" rx="0.8" fill="currentColor" />
	{/if}
</svg>

<style>
	.logo {
		flex: none;
		display: block;
	}
</style>
