<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { dyed, lettersOf, rowsOf, type Chunk, type Inked, type Style } from '../inked/ink.ts';
	import InkLine from '../inked/InkLine.svelte';
	import { knowsHex } from '../inked/write.ts';
	import { roman } from './design.ts';
	import type { GearStudio } from './studio.svelte.ts';
	import { colorsLore, colorsNames, unitsOf } from './write.ts';

	let { studio }: { studio: GearStudio } = $props();

	type Line = { chunks: Chunk[]; styles: readonly Style[] };
	const MOST = 12;

	const piece = $derived(studio.piece);
	const kit = $derived(studio.kit!);
	const plain = (text: string, color: string): Line => ({ chunks: [{ text, color }], styles: [] });

	function inked(text: Inked, colored: boolean, fallback: string): Line[] {
		if (!colored) return rowsOf(text.text).map((row) => plain(row || ' ', fallback));
		let from = 0;
		const total = unitsOf(text).length;
		const sixteen = !knowsHex({ format: kit.format, data: kit.data, sign: '' });
		return rowsOf(text.text).map((row) => {
			const units = lettersOf(row);
			const chunks = dyed(units, text.stops, { sixteen }, from, total);
			from += units.length;
			return { chunks: chunks.length ? chunks : [{ text: ' ', color: fallback }], styles: text.styles };
		});
	}

	const lines = $derived.by((): Line[] => {
		if (!piece) return [];
		const charms = kit.charms.filter((c) => piece.charms[c.id]);
		const head = piece.name ? inked(piece.name, colorsNames(kit), '#ffffff') : [plain(studio.name(piece.id), charms.length ? '#55ffff' : '#ffffff')];
		const pattern = kit.trims.patterns.find((p) => p.id === piece.trim?.pattern);
		const material = kit.trims.materials.find((m) => m.id === piece.trim?.material);
		const about = [
			...(pattern && material ? [plain(pattern.name, material.color ?? '#aaaaaa'), plain(material.name, material.color ?? '#aaaaaa')] : []),
			...charms.map((c) => plain(c.most === 1 && piece.charms[c.id] === 1 ? c.name : `${c.name} ${roman(piece.charms[c.id])}`, c.curse ? '#ff5555' : '#aaaaaa'))
		];
		const tail = [...(piece.lore ? inked(piece.lore, colorsLore(kit), '#aa00aa') : []), ...(piece.forever ? [plain(t('gear.forever'), '#5555ff')] : [])];
		const room = Math.max(1, MOST - head.length - tail.length);
		const cut = about.length > room ? [...about.slice(0, room), plain(t('gear.andMore', { n: about.length - room }), '#777777')] : about;
		return [...head, ...cut, ...tail];
	});

	$effect(() => void studio.learn(lines.flatMap((l) => l.chunks.map((c) => c.text)).join('')));
</script>

{#if lines.length}
	<div class="tip">
		{#each lines as { chunks, styles }, i (i)}
			{#if studio.face}<InkLine face={studio.face} learned={studio.learned} {chunks} {styles} scale={1.7} />{:else}<p>{#each chunks as { text, color }, n (n)}<span style:color>{text}</span>{/each}</p>{/if}
		{/each}
	</div>
{/if}

<style>
	.tip {
		position: absolute;
		z-index: 1;
		top: 14px;
		left: 14px;
		display: grid;
		max-width: min(270px, 46%);
		box-sizing: border-box;
		padding: 7px 8px 6px;
		border: 2px solid #2a0a5e;
		border-radius: 4px;
		outline: 2px solid #100010;
		background: #140714;
		pointer-events: none;
	}

	p {
		margin: 0;
		font: 600 12.5px/1.6 ui-monospace, Consolas, monospace;
	}
</style>
