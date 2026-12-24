<script lang="ts">
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import MacClose from '#lib/ui/MacClose.svelte';
	import { MAC } from '#lib/ui/platform.ts';
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { InstancesFacade } from '#lib/packages/instances/index.ts';
	import { convertFileSrc } from '@tauri-apps/api/core';
	import { fade } from 'svelte/transition';
	import { ChevronLeft, ChevronRight, ExternalLink, Trash2, X } from '@lucide/svelte';
	import PixelSays from '../PixelSays.svelte';
	import ConfirmDelete from '../ConfirmDelete.svelte';
	import { tip } from '../tooltip';
	import { errorText } from '../home/describe';

	type Shot = { name: string; size: number; modified: number | null };

	let { rowId }: { rowId: string } = $props();

	const instances = new InstancesFacade();

	let shots = $state<Shot[]>([]);
	let loading = $state(true);
	let error = $state<string | null>(null);
	let open = $state<number | null>(null);
	let removing = $state<Shot | null>(null);

	function src(name: string): string {
		return convertFileSrc(`${rowId}/screenshots/${name}`, 'blau-img');
	}

	function when(sec: number | null): string {
		return sec ? new Date(sec * 1000).toLocaleString(intlTag(), { dateStyle: 'medium', timeStyle: 'short' }) : '';
	}

	async function load() {
		loading = true;
		error = null;
		try {
			shots = await invoke<Shot[]>('instance_screenshots', { rowId });
		} catch (e) {
			error = errorText(e);
		} finally {
			loading = false;
		}
	}

	function askRemove(i: number) {
		removing = shots[i] ?? null;
	}

	async function remove(s: Shot) {
		try {
			await invoke('instance_screenshot_delete', { rowId, name: s.name });
			shots = shots.filter((x) => x.name !== s.name);
			if (!shots.length) open = null;
			else if (open !== null) open = Math.min(open, shots.length - 1);
		} catch (e) {
			error = errorText(e);
		}
	}

	function step(d: number) {
		if (open === null || !shots.length) return;
		open = (open + d + shots.length) % shots.length;
	}

	function onKey(e: KeyboardEvent) {
		if (open === null || removing) return;
		if (e.key === 'Escape' || e.key === 'Backspace') {
			e.preventDefault();
			e.stopImmediatePropagation();
			open = null;
		} else if (e.key === 'ArrowRight') step(1);
		else if (e.key === 'ArrowLeft') step(-1);
		else if (e.key === 'Delete') askRemove(open);
	}

	$effect(() => {
		void rowId;
		void load();
	});
</script>

<svelte:window onkeydowncapture={onKey} />

<div class="shots">
	<div class="bar">
		<span class="count">{t('instance.shots.count', { n: shots.length })}</span>
	</div>

	{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}

	{#if !loading && shots.length === 0}
		<PixelSays>{t('instance.shots.empty')}</PixelSays>
	{:else}
		<div class="grid">
			{#each shots as s, i (s.name)}
				<button type="button" class="shot ui-glass" onclick={() => (open = i)}>
					<img src={src(s.name)} alt={s.name} loading="lazy" decoding="async" />
					<span class="shot__when">{when(s.modified)}</span>
				</button>
			{/each}
		</div>
	{/if}
</div>

{#if open !== null && shots[open]}
	{@const s = shots[open]}
	<div class="viewer" transition:fade={{ duration: 120 }} role="presentation">
		<div class="viewer__bar" role="presentation" onclick={(e) => e.stopPropagation()}>
			{#if MAC}<MacClose onclick={() => (open = null)} />{/if}
			<span class="viewer__name">{when(s.modified)}</span>
			<button
				type="button"
				class="ui-icon-btn"
				aria-label={t('browse.explorer')}
				use:tip={{ text: t('instance.shots.openFile'), side: 'bottom' }}
				onclick={() => instances.browseOpen(rowId, `screenshots/${s.name}`).catch((e) => (error = errorText(e)))}
			>
				<ExternalLink size={16} />
			</button>
			<button
				type="button"
				class="ui-icon-btn danger"
				aria-label={t('common.delete')}
				use:tip={{ text: t('common.delete'), side: 'bottom' }}
				onclick={() => askRemove(open!)}
			>
				<Trash2 size={16} />
			</button>
			{#if !MAC}
				<button type="button" class="ui-icon-btn" aria-label={t('common.close')} onclick={() => (open = null)}><X size={18} /></button>
			{/if}
		</div>
		{#if shots.length > 1}
			<button
				type="button"
				class="viewer__nav viewer__nav--prev ui-icon-btn"
				aria-label="←"
				onclick={(e) => {
					e.stopPropagation();
					step(-1);
				}}
			>
				<ChevronLeft size={22} />
			</button>
			<button
				type="button"
				class="viewer__nav viewer__nav--next ui-icon-btn"
				aria-label="→"
				onclick={(e) => {
					e.stopPropagation();
					step(1);
				}}
			>
				<ChevronRight size={22} />
			</button>
		{/if}
		<img class="viewer__img" src={src(s.name)} alt={s.name} />
	</div>
{/if}

{#if removing}
	{@const s = removing}
	<ConfirmDelete
		above
		title={t('instance.shots.deleteTitle')}
		text={t('instance.shots.deleteText', { date: when(s.modified) || s.name })}
		onconfirm={() => void remove(s)}
		onclose={() => (removing = null)}
	/>
{/if}

<style>
	.shots {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 10px;
		min-height: 0;
	}

	.bar {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.count {
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.grid {
		display: grid;
		flex: 1;
		grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
		grid-auto-rows: min-content;
		gap: 10px;
		min-height: 0;
		padding: 2px;
		overflow-y: auto;
	}

	.shot {
		position: relative;
		padding: 0;
		overflow: hidden;
		border: 0;
		border-radius: var(--ui-radius);
		aspect-ratio: 16 / 9;
		cursor: zoom-in;
	}

	.shot img {
		width: 100%;
		height: 100%;
		object-fit: cover;
		transition: transform 0.25s ease;
	}

	.shot:hover img {
		transform: scale(1.04);
	}

	.shot__when {
		position: absolute;
		right: 0;
		bottom: 0;
		left: 0;
		padding: 16px 8px 6px;
		background: linear-gradient(transparent, rgb(0 0 0 / 0.65));
		color: #fff;
		font-size: 11px;
		text-align: left;
		opacity: 0;
		transition: opacity 0.15s ease;
	}

	.shot:hover .shot__when {
		opacity: 1;
	}

	.viewer {
		position: fixed;
		inset: var(--ui-titlebar) 0 0 0;
		z-index: 60;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 56px 72px 24px;
		background: rgb(0 0 0 / 0.85);
	}

	.viewer__bar {
		position: absolute;
		top: 12px;
		right: 14px;
		left: 14px;
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.viewer__name {
		flex: 1;
		color: #fff;
		font-size: 13px;
	}

	.viewer__img {
		max-width: 100%;
		max-height: 100%;
		border-radius: 10px;
		object-fit: contain;
	}

	.viewer__nav {
		position: absolute;
		top: 50%;
		transform: translateY(-50%);
	}

	.viewer__nav--prev {
		left: 16px;
	}

	.viewer__nav--next {
		right: 16px;
	}
</style>
