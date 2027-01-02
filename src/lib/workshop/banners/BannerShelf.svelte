<script lang="ts">
	import { Plus, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { SavedBanner } from './api.ts';
	import BannerTile from './BannerTile.svelte';
	import type { Design } from './design.ts';
	import { paperFor } from './dyes.ts';
	import DyeRow from './DyeRow.svelte';
	import { CYRILLIC, DIGITS, LATIN, letter } from './letters.ts';
	import { dyeName, layerName } from './loom.ts';
	import { PRESETS } from './presets.ts';
	import type { BannerStudio } from './studio.svelte.ts';

	let { studio }: { studio: BannerStudio } = $props();

	type Tab = 'patterns' | 'ready' | 'letters' | 'mine';

	let tab = $state<Tab>('patterns');
	let doomed = $state.raw<SavedBanner | null>(null);

	const tabs = $derived((['patterns', 'ready', 'letters', 'mine'] as const).map((id) => ({ id, label: t(`banners.tab.${id}`) })));
	const { base, layers } = $derived(studio.design);
	const paper = $derived(paperFor(studio.brush, base));
	const picked = $derived(studio.picked);
	const paints = $derived.by(() => {
		if (picked === null || !studio.kit) return t('banners.colorNext');
		if (picked < 0) return t('banners.colorBase');
		const layer = layers[picked];
		return layer ? t('banners.colorLayer', { name: layerName(studio.kit, layer.pattern, layer.color) }) : t('banners.colorNext');
	});
	const signs = [CYRILLIC, LATIN, DIGITS];
	const sheets = $derived(
		signs.map((row) => row.flatMap((sign): { sign: string; design: Design }[] => {
			const design = letter(sign, studio.brush, paper);
			return design ? [{ sign, design }] : [];
		}))
	);
</script>

{#if studio.kit && studio.cloths}
	{@const { kit, cloths } = studio}
	<section class="shelf">
		<Segments items={tabs} value={tab} label={t('banners.shelf')} onpick={(next) => (tab = next)} />
		{#if tab === 'patterns' || tab === 'letters'}
			<div class="paint">
				<p class="paint__what" aria-live="polite">{tab === 'letters' ? t('banners.colorLetter') : paints}</p>
				<DyeRow ids={studio.dyes} value={tab === 'letters' ? studio.brush : studio.color} label={t('banners.colors')} name={(id) => dyeName(kit, id)} onpick={(id) => (tab === 'letters' ? (studio.brush = id) : studio.dye(id))} />
			</div>
		{/if}
		<div class="scroll">
			{#if tab === 'patterns'}
				<div class="grid">
					{#each studio.patterns as p (p.id)}
						{@const name = layerName(kit, p.id, studio.brush)}
						<button type="button" class="tile" aria-label={name} use:tip={{ text: p.needsItem && kit.loom ? `${name}. ${t('banners.needsItem')}` : name, side: 'left' }} onclick={() => studio.add(p.id)}>
							<BannerTile {cloths} design={{ base: paper, layers: [{ pattern: p.id, color: studio.brush }] }} />
						</button>
					{/each}
				</div>
			{:else if tab === 'ready'}
				<div class="grid grid--wide">
					{#each PRESETS as { id, design } (id)}
						<button type="button" class="tile" onclick={() => studio.wear(design)}>
							<BannerTile {cloths} {design} />
							<span class="tile__name">{t(`banners.ready.${id}`)}</span>
						</button>
					{/each}
				</div>
			{:else if tab === 'letters'}
				{#each sheets as row, i (i)}
					<div class="grid grid--row">
						{#each row as { sign, design } (sign)}
							<button type="button" class="tile" aria-label={sign} use:tip={{ text: sign, side: 'top' }} onclick={() => studio.wear(design)}><BannerTile {cloths} {design} /></button>
						{/each}
					</div>
				{/each}
			{:else}
				<div class="grid grid--wide">
					<button type="button" class="tile tile--new" onclick={() => studio.begin()}><Plus size={26} /><span class="tile__name">{t('banners.begin')}</span></button>
					{#each studio.shelf as saved (saved.id)}
						<div class="own" class:own--on={saved.id === studio.savedId}>
							<button type="button" class="tile" onclick={() => studio.resume(saved)}>
								<BannerTile {cloths} design={saved.design} />
								<span class="tile__name">{saved.name}</span>
							</button>
							<button type="button" class="own__bin" aria-label={t('banners.forget')} use:tip={{ text: t('ink.forgetYes'), side: 'top' }} onclick={() => (doomed = saved)}><Trash2 size={14} /></button>
						</div>
					{/each}
				</div>
				{#if studio.shelfReady && !studio.shelf.length}<p class="none">{t('banners.noneSaved')}</p>{/if}
			{/if}
		</div>
	</section>
{/if}

{#if doomed}
	{@const { id } = doomed}
	<ConfirmDelete
		title={t('banners.forget')}
		text={t('banners.forgetText')}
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
		flex-direction: column;
		gap: 13px;
		min-height: 0;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.shelf > :global(.segments) {
		flex-wrap: wrap;
	}

	.shelf > :global(.segments > button) {
		flex: 1 0 auto;
		justify-content: center;
		padding-inline: 8px;
	}

	.paint__what {
		margin: 0 2px 9px;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 700;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.scroll {
		flex: 1;
		min-height: 0;
		overflow: hidden auto;
		margin: 0 -4px;
		padding: 3px 5px 4px;
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(6, minmax(0, 1fr));
		gap: 9px;
	}

	.grid--wide {
		grid-template-columns: repeat(4, minmax(0, 1fr));
	}

	.grid--row + .grid--row {
		margin-top: 16px;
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
		transition: transform 0.18s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.tile :global(canvas) {
		border-radius: 6px;
		box-shadow: 0 0 0 2px var(--ui-ink);
	}

	.tile:hover {
		color: var(--ui-text-strong);
	}

	.tile:hover :global(canvas) {
		box-shadow: 0 0 0 2px var(--ui-accent);
	}

	:global(html[data-pad]) .tile:focus :global(canvas) {
		box-shadow: none;
	}

	.tile:active {
		transform: scale(0.95);
	}

	.tile__name {
		display: block;
		margin-top: 6px;
		overflow: hidden;
		font-size: 12px;
		font-weight: 600;
		line-height: 1.25;
		overflow-wrap: anywhere;
		text-align: center;
	}

	.tile--new {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		min-height: 128px;
		border: 2px dashed var(--ui-line);
	}

	.own {
		position: relative;
	}

	.own--on .tile :global(canvas) {
		box-shadow: 0 0 0 2.5px var(--ui-accent);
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

	@media (max-width: 1140px) {
		.grid {
			grid-template-columns: repeat(4, minmax(0, 1fr));
		}

		.grid--wide {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}

		.shelf {
			padding: 10px;
		}
	}

	.none {
		margin: 14px 2px 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}
</style>
