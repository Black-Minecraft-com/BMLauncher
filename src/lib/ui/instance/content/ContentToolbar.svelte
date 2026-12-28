<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { ArrowDownUp, Check, Compass, Gauge, RefreshCw, Search } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Menu from '#lib/ui/Menu.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import UpdateAllDialog from './UpdateAllDialog.svelte';
	import type { ContentModel } from './ContentModel.svelte.ts';
	import type { ContentSortKey } from './contentRow.ts';

	let {
		model,
		onfind,
		onboost
	}: { model: ContentModel; onfind: () => void; onboost: () => void } = $props();

	const SORTS: readonly ContentSortKey[] = ['name', 'modified', 'size'];
	let choosing = $state(false);
	const updates = $derived(model.updates);
	const empty = $derived(model.rows.length === 0);
</script>

<div class="toolbar" class:toolbar--empty={empty}>
	{#if !empty}
		<label class="search">
			<Search size={15} />
			<input class="search__input" type="search" placeholder={t('content.search')} bind:value={model.query} />
		</label>
		<Menu label={t('library.sort')} text={t(`content.sort.${model.sortKey}`)} icon={ArrowDownUp}>
			{#snippet children(close)}
				{#each SORTS as key (key)}
					<button type="button" class="menu-item" onclick={() => (model.setSort(key), close())}>
						<span class="pick">{#if model.sortKey === key}<Check size={15} />{/if}</span>
						{t(`content.sort.${key}`)}
					</button>
				{/each}
				<div class="menu-sep"></div>
				<button type="button" class="menu-item" onclick={() => (model.sortDir = model.sortDir === 'asc' ? 'desc' : 'asc')}>
					<span class="pick"></span>
					{model.sortDir === 'asc' ? t('content.dir.asc') : t('content.dir.desc')}
				</button>
			{/snippet}
		</Menu>
	{/if}
	{#if !empty}
		{#if model.kind === 'mod' && !model.locked}
			<button type="button" class="ui-btn" onclick={onboost}><Gauge size={15} /> {t('boost.button')}</button>
		{/if}
		<button type="button" class="ui-btn ui-btn--accent" onclick={onfind}><Compass size={15} /> {t('content.add')}</button>
	{/if}
</div>

{#if !empty}
	<div class="chips">
		<button type="button" class="chip" class:chip--on={model.updatesOnly} aria-pressed={model.updatesOnly} onclick={() => (model.updatesOnly = !model.updatesOnly)}>
			{t('content.filter.updates')}{model.updateCount > 0 ? ` ${model.updateCount}` : ''}
		</button>
		<button type="button" class="chip" class:chip--on={model.disabledOnly} aria-pressed={model.disabledOnly} onclick={() => (model.disabledOnly = !model.disabledOnly)}>
			{t('content.filter.disabled')}
		</button>
		{#if model.kind !== 'datapack'}
			<button type="button" class="chip" class:chip--on={model.grouped} aria-pressed={model.grouped} onclick={() => model.setGrouped(!model.grouped)}>
				{t('content.filter.groups')}
			</button>
		{/if}
		<span class="count">{t('instance.mods.count', { on: model.enabledCount, total: model.rows.length })}</span>
		<button
			type="button"
			class="ui-icon-btn"
			aria-label={t('updates.recheck')}
			use:tip={{ text: t('updates.recheck'), side: 'bottom' }}
			disabled={updates.loading || updates.busy}
			onclick={() => updates.check(true)}
		>
			<RefreshCw size={15} class={updates.loading ? 'spin' : ''} />
		</button>
		{#if model.updateCount > 0}
			<button type="button" class="ui-btn" disabled={updates.busy || updates.loading} onclick={() => (choosing = true)}>
				{#if updates.pending.size > 1}<PixelRunner size={14} /> {t('updates.updating')}{:else}{t('updates.updateAll')}{/if}
			</button>
		{/if}
	</div>
{/if}

{#if choosing}<UpdateAllDialog {updates} onclose={() => (choosing = false)} />{/if}

<style>
	.toolbar--empty {
		justify-content: flex-end;
	}

	.toolbar,
	.chips {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.search {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 8px;
		min-width: 180px;
		padding: 0 12px;
		border-radius: 10px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
	}

	.search__input {
		flex: 1;
		min-width: 0;
		padding: 9px 0;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
	}

	.pick {
		display: inline-flex;
		width: 15px;
	}

	.chip {
		padding: 4px 12px;
		border: 0;
		border-radius: 999px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.chip:hover {
		color: var(--ui-text-strong);
	}

	.chip--on,
	.chip--on:hover {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}

	.count {
		margin-left: auto;
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
