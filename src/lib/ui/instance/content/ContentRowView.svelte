<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { ArrowLeftRight, FileBox, GripVertical, Lock, Package, Palette, Sparkles, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import Checkbox from '#lib/ui/Checkbox.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import ContentRowMenu from './ContentRowMenu.svelte';
	import type { ContentModel } from './ContentModel.svelte.ts';
	import type { ContentRow } from './contentRow.ts';

	let { model, row, nested }: { model: ContentModel; row: ContentRow; nested: boolean } = $props();

	const ICONS = { mod: Package, resourcepack: Palette, shader: Sparkles, datapack: FileBox } as const;
	const updates = $derived(model.updates);
	const working = $derived(model.busy.has(row.file) || updates.pending.has(row.path));
	const Fallback = $derived(ICONS[row.kind]);
	const meta = $derived(
		[row.authors, row.world ? t('updates.world', { world: row.world }) : '', row.isDir ? t('instance.packs.folder') : ''].filter(Boolean).join(' · ')
	);
	const draggable = $derived(model.grouped && row.kind !== 'datapack');
	const drag = $derived(model.groups.drag);
	const groupId = $derived(model.groups.book.groupOf(row.path)?.id ?? 'none');
	const line = $derived(drag.line(row.path));

	function grab(e: PointerEvent) {
		const picked = model.selection.has(row.key) ? model.selectedRows.map((r) => r.path) : [];
		const paths = picked.includes(row.path) ? [row.path, ...picked.filter((p) => p !== row.path)] : [row.path];
		drag.begin(e, paths, row.name);
	}
</script>

<div
	class="row"
	class:row--off={!row.enabled}
	class:row--picked={model.selection.has(row.key)}
	class:row--nested={nested}
	class:row--ours={row.ours}
	role="row"
	tabindex="-1"
	class:row--lifted={drag.isDragged(row.path)}
	class:row--zone={draggable && drag.zone(groupId === 'none' ? null : groupId)}
	class:row--line-before={line === 'before'}
	class:row--line-after={line === 'after'}
	data-drop-row={draggable ? '' : undefined}
	data-group={groupId}
	data-path={row.path}
>
	<span class="lead" role="cell">
		{#if draggable}<span class="grip" aria-hidden="true" onpointerdown={grab}><GripVertical size={14} /></span>{/if}
		<Checkbox quiet checked={model.selection.has(row.key)} onchange={(on) => model.selection.toggle(row.key, on)}>
			{row.name}
		</Checkbox>
	</span>
	<span class="project" role="cell">
		<span class="project__icon" class:project__icon--ours={row.ours}>
			{#if row.ours}<Pixel size={40} />{:else if row.iconUrl}<img src={row.iconUrl} alt="" width="36" height="36" loading="lazy" />{:else}<Fallback size={18} />{/if}
		</span>
		<span class="project__text">
			<span class="project__name">{row.name}{#if row.frozen}<span class="lock" use:tip={{ text: t('content.row.frozen'), side: 'top' }}><Lock size={12} /></span>{/if}</span>
			{#if row.ours}<span class="ours" use:tip={{ text: t('content.row.oursTip'), side: 'bottom' }}>{t('content.row.ours')}</span>{:else if meta}<span class="project__meta">{meta}</span>{/if}
		</span>
	</span>
	<span class="version" role="cell">
		<span class="version__text">
			<span class="version__num">
				{#if row.version && row.update}{t('updates.versionArrow', { from: row.version, to: row.update })}{:else}{row.version ?? ''}{/if}
			</span>
			<span class="version__file">{row.file}</span>
		</span>
		{#if row.update}
			<button
				type="button"
				class="update"
				disabled={working || updates.upgradingLoader || model.locked}
				use:tip={{ text: t('instance.mods.updateTip', { version: row.update }), side: 'bottom' }}
				onclick={() => updates.update([row.path])}
			>
				{#if updates.pending.has(row.path)}<PixelRunner size={13} /> {t('updates.updating')}{:else}{t('updates.update')}{/if}
			</button>
		{/if}
	</span>
	<span class="actions" role="cell">
		{#if row.projectId && !row.world}
			<button
				type="button"
				class="ui-icon-btn"
				aria-label={t('content.row.switch')}
				use:tip={{ text: t('content.row.switch'), side: 'bottom' }}
				disabled={working || model.locked}
				onclick={() => (model.switching = row)}
			>
				<ArrowLeftRight size={15} />
			</button>
		{/if}
		{#if model.canToggle}
			{#if model.locked}
				<span class="locked" use:tip={{ text: t('instance.lock.togglesLocked'), side: 'left' }}>
					<Switch checked={model.switchedOn(row)} disabled onchange={() => undefined}>
						{row.enabled ? t('instance.mods.on') : t('instance.mods.off')}
					</Switch>
				</span>
			{:else}
				<Switch checked={model.switchedOn(row)} disabled={working} onchange={(v) => model.toggle(row, v)}>
					{row.enabled ? t('instance.mods.on') : t('instance.mods.off')}
				</Switch>
			{/if}
		{/if}
		{#if model.canRemove && !row.frozen}
			<button
				type="button"
				class="ui-icon-btn"
				aria-label={t('instance.mods.remove')}
				use:tip={{ text: t('instance.mods.remove'), side: 'bottom' }}
				disabled={working}
				onclick={() => model.askRemove(row)}
			>
				<Trash2 size={15} />
			</button>
		{/if}
		<ContentRowMenu {model} {row} />
	</span>
</div>

<style>
	.locked {
		display: inline-flex;
		cursor: not-allowed;
	}

	.row {
		position: relative;
		display: grid;
		grid-template-columns: var(--content-cols);
		align-items: center;
		gap: 14px;
		min-height: 54px;
		padding: 8px 12px;
		border-radius: 9px;
		transition: background-color 0.15s ease;
	}

	.row:hover {
		background: var(--ui-surface-hover);
	}

	.row--picked,
	.row--picked:hover {
		background: var(--ui-accent-tint);
	}

	.row--off .project,
	.row--off .version {
		opacity: 0.55;
	}

	.row--lifted {
		opacity: 0.4;
	}

	.row--zone,
	.row--zone:hover {
		background: var(--ui-accent-tint);
	}

	.row--line-before::before,
	.row--line-after::after {
		content: '';
		position: absolute;
		left: 8px;
		right: 8px;
		height: 3px;
		border-radius: 2px;
		background: var(--ui-accent);
		pointer-events: none;
	}

	.row--line-before::before {
		top: -2px;
	}

	.row--line-after::after {
		bottom: -2px;
	}

	.row--nested {
		padding-left: 26px;
	}

	.lead {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.grip {
		display: flex;
		margin-left: -10px;
		padding: 4px 2px;
		border-radius: 6px;
		color: var(--ui-text-muted);
		cursor: grab;
		touch-action: none;
		transition: background-color 0.15s ease, color 0.15s ease;
	}

	.grip:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.project {
		display: flex;
		align-items: center;
		gap: 12px;
		min-width: 0;
	}

	.project__icon {
		display: grid;
		place-items: center;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		overflow: hidden;
		border-radius: 9px;
		background: var(--ui-field);
		color: var(--ui-text-muted);
	}

	.project__icon img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.project__text,
	.version__text {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.project__name {
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.project__meta,
	.version__file {
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.row--ours {
		background: color-mix(in srgb, var(--ui-accent) 6%, transparent);
	}

	.project__icon--ours {
		overflow: visible;
		background: color-mix(in srgb, var(--ui-accent) 14%, transparent);
	}

	.ours {
		display: inline-flex;
		align-items: center;
		align-self: flex-start;
		padding: 2px 8px;
		border-radius: 999px;
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
		font-size: 11px;
		font-weight: 700;
		cursor: help;
	}

	.lock {
		display: inline-flex;
		margin-left: 6px;
		color: var(--ui-text-muted);
		vertical-align: middle;
	}

	.version {
		display: flex;
		align-items: center;
		gap: 12px;
		min-width: 0;
	}

	.version__num {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
	}

	.actions {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 10px;
	}

	.update {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 4px 10px;
		border: 0;
		border-radius: 8px;
		background: var(--ui-field);
		color: var(--ui-text-strong);
		font: inherit;
		font-size: 12px;
		flex-shrink: 0;
		font-weight: 700;
		cursor: pointer;
	}

	.update:hover:not(:disabled) {
		background: var(--ui-surface-hover);
	}
</style>
