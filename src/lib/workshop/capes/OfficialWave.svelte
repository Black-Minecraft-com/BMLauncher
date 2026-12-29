<script lang="ts">
	import CapeWave from './CapeWave.svelte';
	import type { Cape } from './design.ts';
	import { officialCape } from './official.ts';

	let { id, live = false, width = 72 }: { id: string; live?: boolean; width?: number } = $props();

	let cape = $state.raw<Cape | null>(null);

	$effect(() => {
		let alive = true;
		cape = null;
		officialCape(id).then(
			(next) => {
				if (alive) cape = next;
			},
			() => void 0
		);
		return () => {
			alive = false;
		};
	});
</script>

<CapeWave capes={cape ? [cape] : []} {live} {width} />
