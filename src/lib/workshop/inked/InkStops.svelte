<script lang="ts">
	import { ArrowLeftRight, Plus, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import ColorField from '#lib/skins/draw/ColorField.svelte';
	import { hsvToRgb, rgbToHsv, type Hsv } from '#lib/skins/draw/color.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { hexOf, MOST_STOPS, PALETTE, readHex, rgbOf } from './ink.ts';
	import type { InkStudio } from './studio.svelte.ts';

	type Pad = Pick<InkStudio, 'design' | 'stop' | 'picked' | 'paint' | 'addStop' | 'turn' | 'dropStop'>;
	let { studio }: { studio: Pad } = $props();

	const stops = $derived(studio.design.stops);
	const color = $derived(stops[studio.stop]);
	let held = $state.raw<Hsv>({ h: 0, s: 0, v: 1 });
	const hsv = $derived(hexOf(hsvToRgb(held)) === color ? held : rgbToHsv(rgbOf(color)));

	function pick(next: Hsv) {
		held = next;
		studio.paint(hexOf(hsvToRgb(next)));
	}

	function typed(e: Event & { currentTarget: HTMLInputElement }) {
		const hex = readHex(e.currentTarget.value);
		if (hex) studio.paint(hex);
		else e.currentTarget.value = color;
	}
</script>

<div class="bar" style:background={stops.length > 1 ? `linear-gradient(90deg, ${stops.join(', ')})` : stops[0]}></div>
<div class="stops" role="group" aria-label={t('ink.tab.colors')}>
	{#each stops as stop, i (i)}
		<button type="button" class="stop" class:stop--on={i === studio.stop} style:background={stop} aria-label={t('ink.stop', { n: i + 1 })} aria-pressed={i === studio.stop} use:tip={{ text: t('ink.stop', { n: i + 1 }), side: 'top' }} onclick={() => (studio.picked = i)}></button>
	{/each}
	{#if stops.length < MOST_STOPS}<button type="button" class="stop stop--new" aria-label={t('ink.addStop')} use:tip={{ text: t('ink.addStop'), side: 'top' }} onclick={() => studio.addStop()}><Plus size={17} /></button>{/if}
</div>
<div class="picker"><ColorField value={hsv} onpick={pick} /></div>
<div class="tools">
	<input type="text" maxlength="7" spellcheck="false" aria-label={t('ink.hex')} value={color} onchange={typed} onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()} />
	<button type="button" class="ui-btn tool" disabled={stops.length < 2} aria-label={t('ink.turn')} use:tip={{ text: t('ink.turn'), side: 'top' }} onclick={() => studio.turn()}><ArrowLeftRight size={17} /></button>
	<button type="button" class="ui-btn tool" disabled={stops.length < 2} aria-label={t('ink.removeStop')} use:tip={{ text: t('ink.removeStop'), side: 'top' }} onclick={() => studio.dropStop()}><Trash2 size={16} /></button>
</div>
<p id="ink-quick">{t('ink.quick')}</p>
<div class="quick" role="group" aria-labelledby="ink-quick">
	{#each PALETTE as { hex } (hex)}
		<button type="button" class="stop" class:stop--on={hex === color} style:background={hex} aria-label={hex} aria-pressed={hex === color} onclick={() => studio.paint(hex)}></button>
	{/each}
</div>

<style>
	.bar {
		height: 26px;
		border-radius: 9px;
		box-shadow: 0 0 0 2px var(--ui-ink);
	}

	.stops,
	.quick {
		display: grid;
		grid-template-columns: repeat(6, 1fr);
		gap: 8px;
		margin: 12px 0 14px;
	}

	.quick {
		grid-template-columns: repeat(8, 1fr);
		margin: 0;
	}

	.stop {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 32px;
		padding: 0;
		border: 0;
		border-radius: 9px;
		box-shadow: inset 0 0 0 1.5px rgb(127 127 127 / 0.5);
		color: var(--ui-text);
		cursor: pointer;
		transition: transform 0.18s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.quick .stop {
		height: 26px;
		border-radius: 7px;
	}

	.stop:hover {
		transform: translateY(-2px);
	}

	.stop--on {
		outline: 2.5px solid var(--ui-accent);
		outline-offset: 2px;
	}

	.stop--new {
		border: 2px dashed var(--ui-line);
		background: none;
		box-shadow: none;
	}

	.picker {
		--field-high: 128px;
		display: grid;
		gap: 12px;
	}

	.tools {
		display: flex;
		gap: 9px;
		margin: 14px 0;
	}

	input {
		flex: 1;
		width: 0;
		min-width: 0;
		height: 36px;
		box-sizing: border-box;
		padding: 0 12px;
		border: 0;
		border-radius: 10px;
		outline: none;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-strong);
		font: 600 14px/1 ui-monospace, Consolas, monospace;
		user-select: text;
	}

	input:focus {
		box-shadow: 0 0 0 2px var(--ui-accent);
	}

	.tool {
		width: 40px;
		height: 36px;
		flex-shrink: 0;
		padding: 0;
	}

	p {
		margin: 0 2px 9px;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 700;
	}
</style>
