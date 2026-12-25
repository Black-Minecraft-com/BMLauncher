<script lang="ts">
	import { Plus, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import ThingIcon from '../recipes/ThingIcon.svelte';
	import type { SavedKit } from './api.ts';
	import { shown, SLOTS, type Kit } from './design.ts';
	import { iconOf, type GearStudio } from './studio.svelte.ts';

	let { studio }: { studio: GearStudio } = $props();

	const MOST_NAME = 40;
	let doomed = $state<SavedKit | null>(null);

	const kinds = $derived((kit: Kit) => {
		const worn = shown(studio.kit!, studio.things, kit);
		return SLOTS.flatMap((slot) => worn[slot] ?? []);
	});
	const title = (kit: Kit) => {
		const own = SLOTS.map((slot) => kit[slot]?.name?.text.trim()).find(Boolean);
		const first = kit.hand ?? kit.chest ?? SLOTS.map((slot) => kit[slot]).find(Boolean);
		return (own ?? (first ? studio.name(first.id) : t('gear.empty'))).slice(0, MOST_NAME);
	};
</script>

{#snippet tile(kit: Kit, name: string, onpick: () => void)}
	<button type="button" class="tile" onclick={onpick}>
		<span class="tile__icons">{#each kinds(kit) as piece, i (i)}<ThingIcon {studio} id={iconOf(piece)} />{/each}</span>
		<span class="tile__name">{name}</span>
	</button>
{/snippet}

<h3>{t('gear.ready')}</h3>
<div class="grid">
	{#each studio.presets as { id, kit } (id)}{@render tile(kit, t(`gear.ready.${id}`), () => studio.wear(kit))}{/each}
</div>
<h3>{t('gear.mine')}</h3>
<div class="grid">
	<button type="button" class="tile tile--new" onclick={() => studio.begin()}><Plus size={24} /><span class="tile__name">{t('gear.begin')}</span></button>
	{#each studio.shelf as entry (entry.id)}
		<div class="own" class:own--on={entry.id === studio.savedId}>
			{@render tile(entry.kit, title(entry.kit), () => studio.resume(entry))}
			<button type="button" class="own__bin" aria-label={t('gear.forget')} use:tip={{ text: t('ink.forgetYes'), side: 'top' }} onclick={() => (doomed = entry)}><Trash2 size={14} /></button>
		</div>
	{/each}
</div>
{#if studio.shelfReady && !studio.shelf.length}<p class="none">{t('gear.noneSaved')}</p>{/if}

{#if doomed}
	{@const { id } = doomed}
	<ConfirmDelete
		title={t('gear.forget')}
		text={t('gear.forgetText')}
		confirmLabel={t('ink.forgetYes')}
		onclose={() => (doomed = null)}
		onconfirm={() => {
			doomed = null;
			void studio.forget(id);
		}}
	/>
{/if}

<style>
	h3 {
		margin: 4px 2px 9px;
		color: var(--ui-text-strong);
		font: 800 14px/1.3 var(--ui-head);
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 8px;
		margin-bottom: 18px;
	}

	.tile {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: space-between;
		gap: 9px;
		width: 100%;
		height: 100%;
		min-height: 102px;
		padding: 11px 6px 9px;
		border: 0;
		border-radius: 12px;
		background: var(--ui-field);
		color: var(--ui-text);
		font: inherit;
		cursor: pointer;
		transition: transform 0.18s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.tile:hover {
		color: var(--ui-text-strong);
		transform: translateY(-2px) rotate(-1deg);
	}

	.tile__icons {
		display: grid;
		grid-template-columns: repeat(3, 28px);
		gap: 5px;
		justify-content: center;
	}

	.tile__name {
		font-size: 12px;
		font-weight: 700;
		line-height: 1.25;
		overflow-wrap: anywhere;
		text-align: center;
	}

	.tile--new {
		justify-content: center;
		border: 2px dashed var(--ui-line);
		background: none;
	}

	.own {
		position: relative;
	}

	.own--on > :global(.tile) {
		box-shadow: inset 0 0 0 2.5px var(--ui-accent);
	}

	.own__bin {
		position: absolute;
		top: 5px;
		right: 5px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		padding: 0;
		border: 0;
		border-radius: 7px;
		background: var(--ui-ink);
		color: #ffffff;
		opacity: 0;
		cursor: pointer;
	}

	.own:hover .own__bin,
	.own__bin:focus-visible {
		opacity: 1;
	}

	.own__bin:hover {
		background: var(--ui-danger);
	}

	.none {
		margin: 0 2px;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}
</style>
