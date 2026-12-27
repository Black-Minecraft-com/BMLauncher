<script lang="ts">
	import { capeFront } from '../api.ts';

	let { url = null, width = 12, height = 19 }: { url?: string | null; width?: number; height?: number } = $props();

	let src = $state<string | null>(null);

	$effect(() => {
		const u = url;
		if (!u) {
			src = null;
			return;
		}
		let alive = true;
		src = null;
		void capeFront(u)
			.then((next) => {
				if (alive) src = next;
			})
			.catch(() => {
				if (alive) src = null;
			});
		return () => {
			alive = false;
		};
	});
</script>

{#if src}
	<img class="cape-art" {src} {width} {height} alt="" draggable="false" />
{:else}
	<svg class="cape-art" {width} {height} viewBox="0 0 10 16" shape-rendering="crispEdges" aria-hidden="true">
		<rect x="0" y="0" width="10" height="16" fill="#7f1217" />
		<rect x="1" y="1" width="8" height="14" fill="#b91c22" />
		<rect x="1" y="1" width="8" height="1" fill="#d42a30" />
		<rect x="1" y="2" width="8" height="1" fill="#f4b41a" />
		<rect x="2" y="2" width="6" height="1" fill="#ffe066" />
		<rect x="4" y="5" width="2" height="1" fill="#f4b41a" />
		<rect x="3" y="6" width="4" height="1" fill="#f4b41a" />
		<rect x="2" y="7" width="6" height="2" fill="#f4b41a" />
		<rect x="3" y="9" width="4" height="1" fill="#c88a12" />
		<rect x="4" y="10" width="2" height="1" fill="#c88a12" />
		<rect x="4" y="6" width="2" height="1" fill="#ffe066" />
		<rect x="3" y="7" width="4" height="1" fill="#ffe066" />
		<rect x="4" y="8" width="2" height="1" fill="#7f1217" />
		<rect x="1" y="13" width="8" height="1" fill="#f4b41a" />
		<rect x="1" y="14" width="8" height="1" fill="#9a171c" />
	</svg>
{/if}

<style>
	.cape-art {
		display: block;
		flex-shrink: 0;
		border-radius: 2px;
		image-rendering: pixelated;
		box-shadow: 0 1px 2px rgb(0 0 0 / 0.35);
	}
</style>
