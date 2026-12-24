<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { Check, ChevronRight, File, Folder, Minus } from '@lucide/svelte';
	import { slide } from 'svelte/transition';
	import { SvelteSet } from 'svelte/reactivity';
	import type { ExportSelection } from './selection.svelte';
	import { formatSize, type CheckState } from './types';

	let { selection }: { selection: ExportSelection } = $props();

	const open = new SvelteSet<string>();

	function toggleOpen(path: string) {
		if (open.has(path)) open.delete(path);
		else open.add(path);
	}
</script>

{#snippet box(state: CheckState)}
	<span class="box" class:box--on={state !== 'off'} aria-hidden="true">
		{#if state === 'on'}<Check size={12} strokeWidth={3} />{:else if state === 'partial'}<Minus size={12} strokeWidth={3} />{/if}
	</span>
{/snippet}

<ul class="tree" role="tree" aria-label={t('export.what')}>
	{#each selection.nodes as top (top.path)}
		{@const state = selection.stateOf(top)}
		{@const expandable = top.children.length > 0}
		{@const expanded = open.has(top.path)}
		<li role="treeitem" aria-selected={state === 'on'} aria-expanded={expandable ? expanded : undefined}>
			<div class="row">
				<button
					type="button"
					class="chevron"
					class:chevron--open={expanded}
					class:chevron--hidden={!expandable}
					tabindex={expandable ? 0 : -1}
					aria-label={top.name}
					onclick={() => toggleOpen(top.path)}
				>
					<ChevronRight size={14} />
				</button>
				<button type="button" class="pick" role="checkbox" aria-checked={state === 'partial' ? 'mixed' : state === 'on'} onclick={() => selection.toggleTop(top)}>
					{@render box(state)}
					{#if top.isDir}<Folder size={15} class="pick__icon" />{:else}<File size={15} class="pick__icon" />{/if}
					<span class="pick__name">{top.name}</span>
					<span class="pick__size">{formatSize(top.size)}</span>
				</button>
			</div>
			{#if expandable && expanded}
				<ul class="tree tree--nested" role="group" transition:slide={{ duration: 140 }}>
					{#each top.children as child (child.path)}
						{@const on = selection.isOn(child.path)}
						<li role="treeitem" aria-selected={on}>
							<button type="button" class="pick pick--child" role="checkbox" aria-checked={on} onclick={() => selection.toggle(child.path)}>
								{@render box(on ? 'on' : 'off')}
								{#if child.isDir}<Folder size={14} class="pick__icon" />{:else}<File size={14} class="pick__icon" />{/if}
								<span class="pick__name">{child.name}</span>
								<span class="pick__size">{formatSize(child.size)}</span>
							</button>
						</li>
					{/each}
				</ul>
			{/if}
		</li>
	{/each}
</ul>

<style>
	.tree {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.tree--nested {
		padding-left: 46px;
	}

	.row {
		display: flex;
		align-items: center;
		gap: 2px;
	}

	.chevron {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		flex-shrink: 0;
		padding: 0;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: var(--ui-text-muted);
		cursor: pointer;
		transition: transform 0.15s ease, color 0.15s ease;
	}

	.chevron:hover {
		color: var(--ui-text-strong);
	}

	.chevron--open {
		transform: rotate(90deg);
	}

	.chevron--hidden {
		visibility: hidden;
	}

	.pick {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 9px;
		min-width: 0;
		padding: 6px 10px 6px 6px;
		border: 0;
		border-radius: 7px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
		transition: background-color 0.12s ease;
	}

	.pick:hover {
		background: var(--ui-surface-hover);
	}

	.pick--child {
		width: 100%;
		color: var(--ui-text-soft);
	}

	.pick :global(.pick__icon) {
		flex-shrink: 0;
		color: var(--ui-text-muted);
	}

	.pick__name {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.pick__size {
		flex-shrink: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
	}

	.box {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		border-radius: 5px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-on-accent);
		transition: background-color 0.12s ease;
	}

	.box--on {
		background: var(--ui-accent);
		box-shadow: none;
	}
</style>
