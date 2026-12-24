<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { Check, Lock, Plus } from '@lucide/svelte';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import Select from '../Select.svelte';
	import { describeVersion, displayName } from '../home/describe';
	import { categoryName } from './labels';
	import type { NewPlace, PlaceRow } from './installWhere';

	let {
		title,
		rows,
		places,
		currentRowId = null,
		preferGame = null,
		onrow,
		onnew,
		onclose
	}: {
		title: string;
		rows: readonly PlaceRow[];
		places: readonly NewPlace[];
		currentRowId?: string | null;
		preferGame?: string | null;
		onrow: (rowId: string) => void;
		onnew: (versionId: string) => void;
		onclose: () => void;
	} = $props();

	const games = $derived([...new Set(places.map((p) => p.game))]);
	let game = $state<string | null>(null);
	let loader = $state<string | null>(null);
	const pickedGame = $derived(
		game && games.includes(game) ? game : preferGame && games.includes(preferGame) ? preferGame : (games[0] ?? null)
	);
	const loaders = $derived(places.filter((p) => p.game === pickedGame));
	const picked = $derived(loaders.find((p) => p.loader === loader) ?? loaders[0] ?? null);
</script>

<Modal title={t('where.title', { title })} {onclose}>
	{#if rows.length}
		<section class="block">
			<h3 class="block__title">{t('where.yours')}</h3>
			<div class="rows">
				{#each rows as r (r.rowId)}
					<button
						type="button"
						class="row"
						class:row--current={r.rowId === currentRowId}
						class:row--locked={r.locked}
						disabled={r.locked}
						onclick={() => onrow(r.rowId)}
					>
						<span class="row__name">{displayName(r)}</span>
						{#if r.locked}
							<span class="row__lock"><Lock size={12} /> {t('instance.lock.on')}</span>
						{:else}
							<span class="row__note">{describeVersion(r.sourceVersionId)}</span>
						{/if}
						{#if r.rowId === currentRowId}<Check size={14} class="row__check" />{/if}
					</button>
				{/each}
			</div>
		</section>
	{:else if places.length}
		<PixelSays>{t('where.none')}</PixelSays>
	{/if}

	{#if places.length}
		<section class="block">
			<h3 class="block__title">{t('where.new')}</h3>
			{#if rows.length}<p class="hint">{t('where.newHint')}</p>{/if}
			<div class="new">
				<div class="new__field">
					<span class="new__label">Minecraft</span>
					<Select value={pickedGame} options={games.map((g) => ({ value: g, label: g }))} label="Minecraft" onchange={(g) => (game = g)} />
				</div>
				{#if picked?.loader}
					<div class="new__field">
						<span class="new__label">{t('filter.loader')}</span>
						<Select
							value={picked.loader}
							options={loaders.map((p) => ({ value: p.loader ?? '', label: categoryName(p.loader ?? '') }))}
							label={t('filter.loader')}
							onchange={(l) => (loader = l)}
						/>
					</div>
				{/if}
			</div>
		</section>
	{:else if !rows.length}
		<PixelSays>{t('where.nothing')}</PixelSays>
	{/if}

	{#snippet actions()}
		<button type="button" class="ui-btn" onclick={onclose}>{t('common.cancel')}</button>
		{#if places.length}
			<button type="button" class="ui-btn ui-btn--accent" disabled={!picked} onclick={() => picked && onnew(picked.versionId)}>
				<Plus size={15} /> {t('where.create')}
			</button>
		{/if}
	{/snippet}
</Modal>

<style>
	.block {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.block__title {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.04em;
	}

	.rows {
		display: flex;
		flex-direction: column;
		gap: 6px;
		max-height: 260px;
		overflow-y: auto;
	}

	.row {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 12px;
		border: 0;
		border-radius: 10px;
		background: var(--ui-field);
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
		transition:
			background-color 0.12s ease,
			color 0.12s ease;
	}

	.row:hover:not(:disabled) {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}

	.row--locked {
		opacity: 0.55;
		cursor: not-allowed;
	}

	.row__lock {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		flex-shrink: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.row__name {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		font-weight: 600;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.row__note {
		color: var(--ui-text-muted);
		font-size: 12px;
		white-space: nowrap;
	}

	.row :global(.row__check) {
		color: var(--ui-accent);
	}

	.new {
		display: flex;
		align-items: flex-end;
		gap: 10px;
		flex-wrap: wrap;
	}

	.new__field {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 150px;
	}

	.new__label {
		color: var(--ui-text-soft);
		font-size: 12px;
	}

	.hint {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
