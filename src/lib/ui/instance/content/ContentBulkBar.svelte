<script lang="ts">
	import { FolderPlus, Power, PowerOff, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Menu from '#lib/ui/Menu.svelte';
	import type { ContentModel } from './ContentModel.svelte.ts';

	let { model }: { model: ContentModel } = $props();

	const count = $derived(model.selection.count);
	const groupable = $derived(model.kind !== 'datapack');
</script>

{#if count > 0}
	<div class="bar" role="toolbar" aria-label={t('content.bulk.label')}>
		<span class="bar__count">{t('content.bulk.selected', { n: count })}</span>
		<button type="button" class="bar__btn" onclick={() => model.selection.clear()}>{t('content.bulk.clear')}</button>
		<span class="bar__sep"></span>
		{#if groupable}
			{#if model.groups.hasAny}
				<Menu label={t('content.bulk.group')} text={t('content.bulk.group')} icon={FolderPlus} chip align="left">
					{#snippet children(close)}
						{#each model.groups.book.groups as g (g.id)}
							<button type="button" class="menu-item" onclick={() => (model.moveSelected(g.id), close())}>{g.name}</button>
						{/each}
						<div class="menu-sep"></div>
						<button type="button" class="menu-item" onclick={() => (model.groupSelected(), close())}>{t('content.group.new')}</button>
						<button type="button" class="menu-item" onclick={() => (model.moveSelected(null), close())}>{t('content.group.ungroup')}</button>
					{/snippet}
				</Menu>
			{:else}
				<button type="button" class="bar__btn" onclick={() => model.groupSelected()}><FolderPlus size={15} /> {t('content.bulk.group')}</button>
			{/if}
		{/if}
		{#if model.canToggle && !model.locked}
			<button type="button" class="bar__btn" onclick={() => model.enableSelected()}><Power size={15} /> {t('content.bulk.enable')}</button>
			<button type="button" class="bar__btn" onclick={() => model.disableSelected()}><PowerOff size={15} /> {t('content.bulk.disable')}</button>
		{/if}
		{#if model.canRemove}
			<button type="button" class="bar__btn bar__btn--danger" aria-label={t('instance.mods.remove')} onclick={() => model.askRemoveSelected()}>
				<Trash2 size={15} />
			</button>
		{/if}
	</div>
{/if}

<style>
	.bar {
		position: fixed;
		z-index: 30;
		bottom: 22px;
		left: 50%;
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 8px 14px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-pop-shadow);
		transform: translateX(-50%);
	}

	.bar__count {
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 700;
	}

	.bar__sep {
		width: 1px;
		height: 20px;
		background: var(--ui-field);
	}

	.bar__btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 5px 10px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	.bar__btn:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.bar__btn--danger {
		color: var(--ui-danger);
	}
</style>
