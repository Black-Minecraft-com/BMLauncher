<script lang="ts">
	import { untrack } from 'svelte';
	import { Bold, Italic, Sparkles, Strikethrough, Underline } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { MOST_LETTERS, MOST_ROWED, MOST_ROWS, STYLES } from '../inked/ink.ts';
	import InkStops from '../inked/InkStops.svelte';
	import { INKS } from '../inked/presets.ts';
	import { InkPad, type Field } from './pad.svelte.ts';
	import type { GearStudio } from './studio.svelte.ts';
	import { colorsLore, colorsNames } from './write.ts';

	let { studio }: { studio: GearStudio } = $props();

	const ICONS = { bold: Bold, italic: Italic, underlined: Underline, strikethrough: Strikethrough, obfuscated: Sparkles };
	const pad = untrack(() => new InkPad(studio));
	const fields = $derived([
		{ id: 'name' as Field, label: t('gear.name') },
		{ id: 'lore' as Field, label: t('gear.lore') }
	]);
	const colored = $derived(!!studio.kit && (pad.field === 'name' ? colorsNames(studio.kit) : colorsLore(studio.kit)));

	function type(el: HTMLInputElement | HTMLTextAreaElement) {
		pad.write(el.value);
		if (el.value !== pad.design.text && !el.value.endsWith('\n') && el.value.trim()) el.value = pad.design.text;
	}
</script>

{#if studio.piece}
	<Segments items={fields} value={pad.field} label={t('gear.tab.words')} onpick={(next) => pad.go(next)} />
	{#key `${studio.slot} ${pad.field}`}
		{#if pad.field === 'name'}
			<input type="text" spellcheck="false" maxlength={MOST_LETTERS} aria-label={pad.label} placeholder={studio.name(studio.piece.id)} value={pad.design.text} oninput={(e) => (e as unknown as InputEvent).isComposing || type(e.currentTarget)} oncompositionend={(e) => type(e.currentTarget)} />
		{:else}
			<textarea rows={MOST_ROWS} spellcheck="false" maxlength={MOST_ROWED} aria-label={pad.label} placeholder={t('gear.loreHint')} value={pad.design.text} oninput={(e) => (e as unknown as InputEvent).isComposing || type(e.currentTarget)} oncompositionend={(e) => type(e.currentTarget)}></textarea>
		{/if}
	{/key}
	{#if colored}
		<div class="styles" role="group" aria-label={t('ink.styles')}>
			{#each STYLES as style (style)}
				{@const Icon = ICONS[style]}
				{@const on = pad.design.styles.includes(style)}
				<button type="button" class="ui-btn style" class:ui-btn--accent={on} aria-pressed={on} aria-label={t(`ink.style.${style}`)} use:tip={{ text: t(`ink.style.${style}`), side: 'top' }} onclick={() => pad.toggle(style)}><Icon size={16} strokeWidth={2.6} /></button>
			{/each}
		</div>
		<div class="inks" role="group" aria-label={t('ink.tab.ready')}>
			{#each INKS as { id, stops } (id)}<button type="button" class="ink" style:background="linear-gradient(90deg, {stops.join(', ')})" aria-label={stops.join(' ')} onclick={() => pad.wear(stops)}></button>{/each}
		</div>
		<InkStops studio={pad} />
	{:else}
		<p class="none">{t('gear.plainWords', { version: studio.version ?? '' })}</p>
	{/if}
{:else}
	<p class="none">{t('gear.pickFirst')}</p>
{/if}

<style>
	input,
	textarea {
		display: block;
		width: 100%;
		box-sizing: border-box;
		margin: 11px 0;
		padding: 10px 12px;
		border: 0;
		border-radius: 11px;
		outline: none;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-strong);
		font: 600 14px/1.4 var(--ui-body, inherit);
		resize: none;
		user-select: text;
	}

	input:focus,
	textarea:focus {
		box-shadow: 0 0 0 2px var(--ui-accent);
	}

	.styles {
		display: grid;
		grid-template-columns: repeat(5, 1fr);
		gap: 7px;
	}

	.style {
		height: 34px;
		padding: 0;
	}

	.inks {
		display: grid;
		grid-template-columns: repeat(6, 1fr);
		gap: 7px;
		margin: 12px 0;
	}

	.ink {
		height: 24px;
		padding: 0;
		border: 0;
		border-radius: 7px;
		cursor: pointer;
	}

	.none {
		margin: 12px 2px;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}
</style>
