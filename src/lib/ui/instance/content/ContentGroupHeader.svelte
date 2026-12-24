<script lang="ts">
	import { ChevronDown, Pencil, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { focusOnMount } from '#lib/ui/focus.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { ContentModel } from './ContentModel.svelte.ts';
	import type { ContentGroup } from './groupBook.ts';

	let { model, group, count }: { model: ContentModel; group: ContentGroup | null; count: number } = $props();

	const groups = $derived(model.groups);
	const id = $derived(group?.id ?? 'none');
	const editing = $derived(!!group && groups.editing === group.id);
	const over = $derived(groups.drag.zone(group?.id ?? null));

	function commit(e: Event & { currentTarget: HTMLInputElement }) {
		if (group) groups.rename(group.id, e.currentTarget.value);
	}

	function startRename() {
		if (!group) return;
		groups.editing = group.id;
	}

	function key(e: KeyboardEvent & { currentTarget: HTMLInputElement }) {
		if (e.key === 'Enter') e.currentTarget.blur();
		if (e.key === 'Escape') groups.editing = null;
	}
</script>

<div
	class="header"
	class:header--over={over}
	role="row"
	tabindex="-1"
	data-drop-group={id}
	data-collapsed={group?.collapsed ? 'true' : 'false'}
>
	{#if group}
		<button
			type="button"
			class="fold"
			class:fold--closed={group.collapsed}
			aria-expanded={!group.collapsed}
			aria-label={group.name}
			onclick={() => groups.toggle(group.id)}
		>
			<ChevronDown size={15} />
		</button>
		{#if editing}
			<input class="name-input" value={group.name} maxlength="40" onblur={commit} onkeydown={key} use:focusOnMount />
		{:else}
			<button type="button" class="name" use:tip={{ text: t('content.group.rename'), side: 'top' }} ondblclick={() => startRename()} onclick={() => groups.toggle(group.id)}>
				{group.name}
			</button>
		{/if}
	{:else}
		<span class="name name--plain">{t('content.group.ungrouped')}</span>
	{/if}
	<span class="count">{count}</span>
	{#if group && !editing}
		<button type="button" class="ui-icon-btn pen" aria-label={t('content.group.renameButton')} use:tip={{ text: t('content.group.renameButton'), side: 'top' }} onclick={() => startRename()}>
			<Pencil size={13} />
		</button>
	{/if}
	{#if group}
		<button type="button" class="ui-icon-btn del" aria-label={t('content.group.delete')} use:tip={{ text: t('content.group.delete'), side: 'top' }} onclick={() => groups.remove(group.id)}>
			<Trash2 size={14} />
		</button>
	{/if}
</div>

<style>
	.header {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 6px 12px;
		border-radius: 9px;
		color: var(--ui-text-muted);
		font-size: 13px;
		font-weight: 700;
		transition: background-color 0.15s ease, box-shadow 0.15s ease;
	}

	.header--over {
		background: var(--ui-accent-tint);
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	.fold {
		display: flex;
		padding: 2px;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: inherit;
		cursor: pointer;
		transition: transform 0.15s ease;
	}

	.fold--closed {
		transform: rotate(-90deg);
	}

	.name {
		padding: 2px 4px;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: var(--ui-text-strong);
		font: inherit;
		cursor: pointer;
	}

	.name--plain {
		cursor: default;
		color: var(--ui-text-muted);
	}

	.name-input {
		min-width: 160px;
		padding: 3px 8px;
		border: 0;
		border-radius: 6px;
		outline: none;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-strong);
		font: inherit;
	}

	.count {
		padding: 1px 8px;
		border-radius: 8px;
		background: var(--ui-field);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.pen {
		opacity: 0;
		transition: opacity 0.15s ease;
	}

	.header:hover .pen,
	.pen:focus-visible {
		opacity: 1;
	}

	.del {
		margin-left: auto;
	}
</style>
