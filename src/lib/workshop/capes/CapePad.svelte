<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { HIGH, WIDE, mirrored } from './design.ts';
	import type { CapeStudio } from './studio.svelte.ts';

	let { studio }: { studio: CapeStudio } = $props();

	let hover = $state<number | null>(null);

	const aimed = $derived(hover === null ? [] : studio.mirror && studio.tool !== 'pipette' ? [hover, mirrored(hover)] : [hover]);

	function cellAt(e: PointerEvent): number {
		const box = (e.currentTarget as HTMLElement).getBoundingClientRect();
		const x = Math.max(0, Math.min(WIDE - 1, Math.floor(((e.clientX - box.left) / box.width) * WIDE)));
		const y = Math.max(0, Math.min(HIGH - 1, Math.floor(((e.clientY - box.top) / box.height) * HIGH)));
		return y * WIDE + x;
	}

	function down(e: PointerEvent) {
		if (e.button !== 0) return;
		e.preventDefault();
		(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
		studio.press(cellAt(e));
	}

	function move(e: PointerEvent) {
		hover = cellAt(e);
		if ((e.currentTarget as HTMLElement).hasPointerCapture(e.pointerId)) studio.drag(hover);
	}
</script>

<div
	class="pad"
	role="img"
	aria-label={t('capes.pad')}
	onpointerdown={down}
	onpointermove={move}
	onpointerup={() => studio.lift()}
	onpointercancel={() => studio.lift()}
	onpointerleave={() => (hover = null)}
>
	{#each studio.cape as color, i (i)}<i style:background={color} class:odd={(i + Math.floor(i / WIDE)) % 2} class:aimed={aimed.includes(i)}></i>{/each}
</div>

<style>
	.pad {
		display: grid;
		grid-template-columns: repeat(10, 1fr);
		width: min(100cqw, 62.5cqh);
		aspect-ratio: 10 / 16;
		overflow: hidden;
		border-radius: 8px;
		box-shadow: var(--ui-sticker);
		cursor: crosshair;
		touch-action: none;
	}

	i {
		position: relative;
		pointer-events: none;
	}

	.odd::after {
		content: '';
		position: absolute;
		inset: 0;
		background: rgb(127 127 127 / 0.1);
	}

	.aimed::before {
		content: '';
		position: absolute;
		z-index: 1;
		inset: 0;
		box-shadow:
			inset 0 0 0 2px #ffffff,
			inset 0 0 0 4px #14161a;
	}
</style>
