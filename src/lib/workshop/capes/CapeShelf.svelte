<script lang="ts">
	import { Plus, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { SavedCape } from './api.ts';
	import CapeTile from './CapeTile.svelte';
	import { PRESETS } from './presets.ts';
	import type { CapeStudio } from './studio.svelte.ts';

	let { studio }: { studio: CapeStudio } = $props();

	let tab = $state<'ready' | 'mine'>('ready');
	let doomed = $state.raw<SavedCape | null>(null);

	const tabs = $derived((['ready', 'mine'] as const).map((id) => ({ id, label: t(`banners.tab.${id}`) })));
</script>

<section class="shelf">
	<Segments items={tabs} value={tab} label={t('capes.shelf')} onpick={(next) => (tab = next)} />
	<div class="scroll">
		<div class="grid">
			{#if tab === 'ready'}
				{#each PRESETS as { id, cape } (id)}
					<button type="button" class="tile" onclick={() => studio.wear(cape)}><CapeTile {cape} /><span>{t(`capes.ready.${id}`)}</span></button>
				{/each}
			{:else}
				<button type="button" class="tile tile--new" onclick={() => studio.begin()}><Plus size={24} /><span>{t('capes.begin')}</span></button>
				{#each studio.shelf as saved (saved.id)}
					<div class="own">
						<button type="button" class="tile" class:tile--on={saved.id === studio.savedId} onclick={() => studio.resume(saved)}><CapeTile cape={saved.cape} /><span>{saved.name}</span></button>
						<button type="button" class="bin" aria-label={t('capes.forget')} use:tip={{ text: t('ink.forgetYes'), side: 'top' }} onclick={() => (doomed = saved)}><Trash2 size={14} /></button>
					</div>
				{/each}
			{/if}
		</div>
		{#if tab === 'mine' && studio.shelfReady && !studio.shelf.length}<p>{t('capes.noneSaved')}</p>{/if}
	</div>
</section>

{#if doomed}
	{@const { id } = doomed}
	<ConfirmDelete
		title={t('capes.forget')}
		text={t('capes.forgetText')}
		confirmLabel={t('ink.forgetYes')}
		onclose={() => (doomed = null)}
		onconfirm={() => {
			doomed = null;
			void studio.forget(id);
		}}
	/>
{/if}

<style>
	.shelf {
		display: flex;
		flex: 0 1 auto;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
	}

	.scroll {
		flex: 0 1 auto;
		min-height: 0;
		margin: 0 -4px;
		padding: 4px;
		overflow: hidden auto;
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		align-items: start;
		gap: 10px;
	}

	.tile {
		display: block;
		width: 100%;
		padding: 0;
		border: 0;
		border-radius: 6px;
		background: none;
		color: var(--ui-text-soft);
		font: inherit;
		cursor: pointer;
	}

	.tile span {
		display: block;
		margin-top: 6px;
		font-size: 12px;
		font-weight: 600;
		line-height: 1.25;
		overflow-wrap: anywhere;
		text-align: center;
	}

	.tile:hover {
		color: var(--ui-text-strong);
	}

	.tile:hover :global(svg:not(.lucide)) {
		box-shadow: 0 0 0 2px var(--ui-text-soft);
	}

	.tile--on :global(svg),
	.tile--on:hover :global(svg:not(.lucide)) {
		box-shadow: 0 0 0 2.5px var(--ui-accent);
	}

	.tile--new {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		min-height: 106px;
		background: var(--ui-chip);
	}

	.own {
		position: relative;
	}

	.bin {
		position: absolute;
		top: 5px;
		right: 5px;
		display: grid;
		place-items: center;
		width: 24px;
		height: 24px;
		padding: 0;
		border: 0;
		border-radius: 7px;
		background: #14161a;
		color: #ffffff;
		opacity: 0;
		cursor: pointer;
	}

	.own:hover .bin,
	.bin:focus-visible {
		opacity: 1;
	}

	.bin:hover {
		background: var(--ui-danger);
	}

	p {
		margin: 14px 2px 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}

	@media (max-width: 1140px) {
		.grid {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}
	}
</style>
