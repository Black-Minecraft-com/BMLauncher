<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Checkbox from '#lib/ui/Checkbox.svelte';
	import ContentGroupHeader from './ContentGroupHeader.svelte';
	import type { ContentModel } from './ContentModel.svelte.ts';
	import ContentRowView from './ContentRowView.svelte';

	let { model }: { model: ContentModel } = $props();

	const visible = $derived(model.visible);
	const keys = $derived(visible.map((r) => r.key));
	const sections = $derived(model.sections);
	const showGroups = $derived(model.grouped && model.kind !== 'datapack');
	const drag = $derived(model.groups.drag);

	$effect(() => () => model.groups.drag.cancel());

	function toBody(node: HTMLElement) {
		document.body.appendChild(node);
		return { destroy: () => node.remove() };
	}
</script>

<div class="table ui-glass" class:table--grouped={showGroups} role="table" aria-label={t('content.table')} data-drop-scroll>
	<div class="head" role="row">
		<span role="columnheader">
			<Checkbox quiet checked={model.selection.allOf(keys)} onchange={(on) => model.selection.setMany(keys, on)}>
				{t('content.selectAll')}
			</Checkbox>
		</span>
		<span role="columnheader">{t('content.col.project')}</span>
		<span role="columnheader">{t('content.col.version')}</span>
		<span role="columnheader" class="head__actions">{t('content.col.actions')}</span>
	</div>
	{#if showGroups}
		{#each sections as section (section.group?.id ?? 'none')}
			{#if section.group || model.groups.hasAny}
				<ContentGroupHeader {model} group={section.group} count={section.rows.length} />
			{/if}
			{#if !section.group?.collapsed}
				{#each section.rows as row (row.key)}
					<ContentRowView {model} {row} nested={!!section.group} />
				{/each}
			{/if}
		{/each}
	{:else}
		{#each visible as row (row.key)}
			<ContentRowView {model} {row} nested={false} />
		{/each}
	{/if}
</div>
{#if drag.active}
	<div class="ghost" use:toBody style:transform="translate({drag.x + 14}px, {drag.y + 10}px)" aria-hidden="true">
		<span class="ghost__name">{drag.label}</span>
		{#if drag.paths.length > 1}<span class="ghost__count">+{drag.paths.length - 1}</span>{/if}
	</div>
{/if}

<style>
	.table {
		--content-cols: 22px minmax(0, 2fr) minmax(0, 1.4fr) 236px;
		flex: 1;
		display: flex;
		flex-direction: column;
		min-height: 0;
		overflow-y: auto;
		padding: 4px 4px 70px;
		border-radius: var(--ui-radius-lg);
	}

	.table--grouped {
		--content-cols: 40px minmax(0, 2fr) minmax(0, 1.4fr) 236px;
	}

	.head {
		display: grid;
		grid-template-columns: var(--content-cols);
		align-items: center;
		gap: 14px;
		padding: 8px 12px;
		color: var(--ui-text-muted);
		font-size: 12px;
		font-weight: 700;
	}

	.ghost {
		position: fixed;
		top: 0;
		left: 0;
		z-index: 9999;
		display: flex;
		align-items: center;
		gap: 8px;
		max-width: 280px;
		padding: 8px 12px;
		border-radius: 10px;
		background: var(--ui-surface);
		box-shadow: 0 8px 24px rgb(0 0 0 / 0.35), inset 0 0 0 1px var(--ui-accent);
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
		pointer-events: none;
		will-change: transform;
	}

	.ghost__name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ghost__count {
		padding: 1px 7px;
		border-radius: 8px;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	:global(body.content-dragging),
	:global(body.content-dragging *) {
		cursor: grabbing !important;
		user-select: none !important;
	}

	.head__actions {
		min-width: 120px;
		text-align: right;
	}
</style>
