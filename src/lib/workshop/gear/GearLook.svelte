<script lang="ts">
	import { Ban } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import ColorField from '#lib/skins/draw/ColorField.svelte';
	import { hsvToRgb, rgbToHsv, type Hsv } from '#lib/skins/draw/color.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { DYES } from '../banners/dyes.ts';
	import { hexOf, readHex, rgbOf } from '../inked/ink.ts';
	import ThingIcon from '../recipes/ThingIcon.svelte';
	import { armorSlots } from './advice.ts';
	import { isArmor, isDyed } from './design.ts';
	import type { GearStudio } from './studio.svelte.ts';
	import { LEATHER } from './tailor.ts';

	let { studio }: { studio: GearStudio } = $props();

	const piece = $derived(studio.piece);
	const trims = $derived(studio.kit!.trims);
	const trimmed = $derived(!!piece && isArmor(piece.id) && trims.patterns.length > 0);
	const painted = $derived(!!piece && isDyed(piece.id));
	const many = $derived(armorSlots.filter((slot) => studio.dressed[slot] && isArmor(studio.dressed[slot].id)).length > 1);
	const color = $derived(piece?.dye ?? LEATHER);
	let held = $state.raw<Hsv>({ h: 0, s: 0, v: 1 });
	const hsv = $derived(hexOf(hsvToRgb(held)) === color ? held : rgbToHsv(rgbOf(color)));

	function pattern(id: string) {
		studio.edit({ trim: { pattern: id, material: piece?.trim?.material ?? trims.materials[0].id } });
	}

	function material(id: string) {
		studio.edit({ trim: { pattern: piece?.trim?.pattern ?? trims.patterns[0].id, material: id } });
	}

	function pick(next: Hsv) {
		held = next;
		studio.edit({ dye: hexOf(hsvToRgb(next)) }, 'dye');
	}

	function typed(e: Event & { currentTarget: HTMLInputElement }) {
		const hex = readHex(e.currentTarget.value);
		if (hex) studio.edit({ dye: hex });
		else e.currentTarget.value = color;
	}
</script>

{#if painted}
	<h3>{t('gear.dye')}</h3>
	<div class="dyes">
		<button type="button" class="dye dye--none" class:on={!piece?.dye} aria-label={t('gear.dyeNone')} use:tip={{ text: t('gear.dyeNone'), side: 'top' }} onclick={() => studio.edit({ dye: null })}><Ban size={15} /></button>
		{#each DYES as { id, hex } (id)}
			<button type="button" class="dye" class:on={piece?.dye === `#${hex}`} style:background="#{hex}" aria-label={`#${hex}`} aria-pressed={piece?.dye === `#${hex}`} onclick={() => studio.edit({ dye: `#${hex}` })}></button>
		{/each}
	</div>
	<div class="picker"><ColorField value={hsv} onpick={pick} /></div>
	<input type="text" maxlength="7" spellcheck="false" aria-label={t('ink.hex')} value={color} onchange={typed} onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()} />
{/if}

{#if trimmed}
	<h3>{t('gear.trimPattern')}</h3>
	<div class="items">
		<button type="button" class="item" class:on={!piece?.trim} aria-label={t('gear.trimNone')} use:tip={{ text: t('gear.trimNone'), side: 'top' }} onclick={() => studio.edit({ trim: null })}><Ban size={20} /></button>
		{#each trims.patterns as { id, name, item } (id)}
			<button type="button" class="item" class:on={piece?.trim?.pattern === id} aria-label={name} aria-pressed={piece?.trim?.pattern === id} use:tip={{ text: name, side: 'top' }} onclick={() => pattern(id)}>{#if item && studio.things.has(item)}<ThingIcon {studio} id={item} />{:else}{name.slice(0, 2)}{/if}</button>
		{/each}
	</div>
	<h3>{t('gear.trimMaterial')}</h3>
	<div class="items">
		{#each trims.materials as { id, name, item } (id)}
			<button type="button" class="item" class:on={piece?.trim?.material === id} aria-label={name} aria-pressed={piece?.trim?.material === id} use:tip={{ text: name, side: 'top' }} onclick={() => material(id)}>{#if item && studio.things.has(item)}<ThingIcon {studio} id={item} />{:else}{name.slice(0, 2)}{/if}</button>
		{/each}
	</div>
{/if}

{#if (trimmed || painted) && many}
	<button type="button" class="ui-btn wide" onclick={() => studio.lookAll()}>{t('gear.lookAll')}</button>
{:else if !trimmed && !painted}
	<p class="none">{t(!piece ? 'gear.pickFirst' : isArmor(piece.id) ? 'gear.look.old' : 'gear.look.none', { version: studio.version ?? '' })}</p>
{/if}

<style>
	h3 {
		margin: 4px 2px 8px;
		color: var(--ui-text-strong);
		font: 800 14px/1.3 var(--ui-head);
	}

	.items {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(46px, 1fr));
		gap: 4px;
		margin-bottom: 14px;
	}

	.item {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 46px;
		padding: 6px;
		border: 0;
		border-radius: 9px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font: 700 12px/1 var(--ui-head);
		cursor: pointer;
	}

	.item > :global(.icon) {
		max-width: 32px;
	}

	.item.on {
		background: var(--ui-accent-tint);
		box-shadow: inset 0 0 0 2.5px var(--ui-accent);
	}

	.dyes {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(28px, 1fr));
		gap: 7px;
		margin-bottom: 12px;
	}

	.dye {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 28px;
		padding: 0;
		border: 0;
		border-radius: 8px;
		box-shadow: inset 0 0 0 1.5px rgb(127 127 127 / 0.5);
		color: var(--ui-text);
		cursor: pointer;
	}

	.dye--none {
		background: var(--ui-field);
	}

	.dye.on {
		outline: 2.5px solid var(--ui-accent);
		outline-offset: 1.5px;
	}

	.picker {
		--field-high: 96px;
		display: grid;
		gap: 10px;
	}

	input {
		width: 100%;
		height: 34px;
		box-sizing: border-box;
		margin: 10px 0 16px;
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

	.wide {
		width: 100%;
		min-height: 36px;
		padding: 5px 9px;
		font-size: 13px;
	}

	.none {
		margin: 12px 2px;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}
</style>
