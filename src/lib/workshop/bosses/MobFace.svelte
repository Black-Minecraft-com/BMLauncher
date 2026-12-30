<script lang="ts">
	const HEADS: Record<string, number[]> = { piglin_brute: [8, 8, 10, 8], vindicator: [8, 8, 8, 10], spider: [40, 12, 8, 8], ravager: [16, 16, 16, 20], warden: [10, 42, 16, 16] };
	const SHEETS: Record<string, number[]> = { ravager: [128, 128], warden: [128, 128], spider: [64, 32], skeleton: [64, 32], stray: [64, 32], bogged: [64, 32], wither_skeleton: [64, 32] };

	let { id, skin, size = 40 }: { id: string; skin: string; size?: number } = $props();

	const head = $derived(HEADS[id] ?? [8, 8, 8, 8]);
	const sheet = $derived(SHEETS[id] ?? [64, 64]);
	const step = $derived(size / Math.max(head[2], head[3]));
</script>

<span class="box" style:width="{size}px" style:height="{size}px">
	<span style:width="{head[2] * step}px" style:height="{head[3] * step}px" style:background-image="url({skin})" style:background-size="{sheet[0] * step}px {sheet[1] * step}px" style:background-position="{-head[0] * step}px {-head[1] * step}px"></span>
</span>

<style>
	.box {
		display: flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
	}

	.box span {
		image-rendering: pixelated;
	}
</style>
