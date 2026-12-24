<script lang="ts">
	import PixelBar from '#lib/ui/PixelBar.svelte';
	import { partOf } from '#lib/ui/pixelBar.ts';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { downloads } from '../downloads/downloads.svelte.ts';
	import { jobStage } from '../downloads/words.ts';
	import { FolderOpen, Package, Server, Share2 } from '@lucide/svelte';
	import { onMount, untrack } from 'svelte';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import Switch from '../Switch.svelte';
	import ExportTree from './ExportTree.svelte';
	import { PackExport } from './packExport.svelte';
	import { formatSize, LOADER_NAMES, type ServerFormat } from './types';

	let { rowId, label, onclose }: { rowId: string; label: string; onclose: () => void } = $props();

	const model = new PackExport(untrack(() => rowId));
	const job = $derived(downloads.liveOn('export', rowId));
	const percent = $derived(downloads.percent(job));
	const formats = $derived<{ id: ServerFormat; label: string }[]>([
		{ id: 'zip', label: t('export.formatZip') },
		{ id: 'folder', label: t('export.formatFolder') }
	]);

	function loaderText(o: { loader: string | null; loaderVersion: string | null }): string {
		const name = o.loader ? (LOADER_NAMES[o.loader] ?? o.loader) : '';
		return o.loaderVersion ? `${name} ${o.loaderVersion}` : name;
	}

	function serverHow(o: { loader: string | null; loaderVersion: string | null; minecraft: string }): string {
		return t('export.serverHow', { loader: loaderText(o), mc: o.minecraft });
	}

	function close() {
		onclose();
	}

	onMount(() => void model.load());
</script>

<Modal title={t('export.title', { name: label })} onclose={close} wide>
	{#if model.loading}
		<p class="muted">{t('export.loading')}</p>
	{:else if model.result}
		{@const r = model.result}
		<div class="done">
			{#if r.target === 'mrpack'}
				<PixelSays>
					<p>{t('export.doneFriend', { file: r.fileName })}</p>
					<p class="soft">{t('export.doneStats', { linked: r.linked, embedded: r.embedded })}</p>
					{#if r.offline}<p class="soft">{t('export.offline')}</p>{/if}
					{#if r.skipped > 0}<p class="soft">{t('export.skipped', { n: r.skipped })}</p>{/if}
				</PixelSays>
			{:else}
				<PixelSays>
					<p>{t('export.doneServer', { file: r.fileName, mods: r.mods })}</p>
					{#if r.clientOnly > 0}<p class="soft">{t('export.clientOnly', { n: r.clientOnly })}</p>{/if}
					{#if r.offline}<p class="soft">{t('export.offlineServer')}</p>{/if}
					{#if r.skipped > 0}<p class="soft">{t('export.skipped', { n: r.skipped })}</p>{/if}
					{#if r.core}
						<p>{t('export.serverReady', { loader: loaderText(r) })}</p>
						{#if r.java}<p>{t('export.java', { java: r.java })}</p>{/if}
						<p class="soft">{t('export.eula')}</p>
					{:else}
						{#if model.serverCore}<p class="soft">{t('export.coreFailed')}</p>{/if}
						<p>{serverHow(r)}</p>
					{/if}
				</PixelSays>
			{/if}
		</div>
	{:else if model.overview}
		{@const o = model.overview}
		<div class="modes" role="tablist">
			<button
				type="button"
				role="tab"
				class="mode"
				class:mode--active={model.target === 'mrpack'}
				aria-selected={model.target === 'mrpack'}
				disabled={model.running}
				onclick={() => (model.target = 'mrpack')}
			>
				<Package size={15} />
				{t('export.forFriend')}
			</button>
			<button
				type="button"
				role="tab"
				class="mode"
				class:mode--active={model.target === 'server'}
				aria-selected={model.target === 'server'}
				disabled={model.running}
				onclick={() => (model.target = 'server')}
			>
				<Server size={15} />
				{t('export.forServer')}
			</button>
		</div>

		{#if model.target === 'mrpack'}
			<div class="fields">
				<label class="ui-label field field--grow">
					{t('export.name')}
					<input class="ui-input" bind:value={model.name} maxlength="120" disabled={model.running} />
				</label>
				<label class="ui-label field">
					{t('export.version')}
					<input class="ui-input" bind:value={model.version} maxlength="40" placeholder="1.0.0" disabled={model.running} />
				</label>
			</div>

			{#if o.iconUrl}
				<div class="icon-row">
					<img class="icon" src={o.iconUrl} alt="" width="36" height="36" />
					<div class="icon-row__switch">
						<Switch checked={model.includeIcon} disabled={model.running} onchange={(v) => (model.includeIcon = v)}>
							{t('export.icon')}
						</Switch>
					</div>
				</div>
			{/if}

			{#if model.selection && model.selection.nodes.length > 0}
				<section class="section">
					<div class="section__head">
						<h3 class="label">{t('export.what')}</h3>
						<span class="muted">{t('export.selected', { size: formatSize(model.selection.size) })}</span>
					</div>
					<div class="tree-box">
						<ExportTree selection={model.selection} />
					</div>
				</section>
				<PixelSays>{t('export.pixelFriend')}</PixelSays>
			{:else}
				<PixelSays>{t('export.empty')}</PixelSays>
			{/if}
		{:else if model.modded}
			<section class="section">
				<h3 class="label">{t('export.format')}</h3>
				<div class="chips">
					{#each formats as f (f.id)}
						<button
							type="button"
							class="chip"
							class:chip--active={model.serverFormat === f.id}
							disabled={model.running}
							onclick={() => (model.serverFormat = f.id)}
						>
							{f.label}
						</button>
					{/each}
				</div>
			</section>
			<div class="core-row">
				<Switch checked={model.serverCore} disabled={model.running} onchange={(v) => (model.serverCore = v)}>
					{t('export.core')}
				</Switch>
			</div>
			<PixelSays>
				<p>{t('export.pixelServer')}</p>
				<p>{model.serverCore ? t('export.pixelCore', { loader: loaderText(o) }) : serverHow(o)}</p>
			</PixelSays>
		{:else}
			<PixelSays>{t('export.pixelVanilla', { mc: o.minecraft })}</PixelSays>
		{/if}

		{#if model.running}
			<div class="progress" role="status">
				<span class="progress__text">{job ? jobStage(job) : t('export.running')}</span>
				<PixelBar part={partOf(percent)} label={t('export.running')} />
			</div>
		{/if}
	{/if}

	{#if model.error}
		<div class="ui-error" role="alert">{model.error}<ProxyFix text={model.error} /></div>
	{/if}

	{#snippet actions()}
		{#if model.result}
			<button type="button" class="ui-btn" onclick={() => model.reveal()}>
				<FolderOpen size={15} />
				{t('export.reveal')}
			</button>
			<button type="button" class="ui-btn ui-btn--accent" onclick={close}>{t('export.done')}</button>
		{:else if model.running}
			<button type="button" class="ui-btn" onclick={() => downloads.cancel(job)}>{t('common.cancel')}</button>
		{:else}
			<button type="button" class="ui-btn" onclick={close}>{t('common.cancel')}</button>
			<button type="button" class="ui-btn ui-btn--accent" disabled={!model.canRun} onclick={() => model.run()}>
				<Share2 size={15} />
				{t('export.run')}
			</button>
		{/if}
	{/snippet}
</Modal>

<style>
	p {
		margin: 0;
	}

	.muted {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.soft {
		margin-top: 6px;
		color: var(--ui-text-muted);
	}

	.done :global(.pixel__bubble p + p) {
		margin-top: 6px;
	}

	.modes {
		display: flex;
		gap: 4px;
	}

	.mode {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		padding: 7px 12px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
		transition: color 0.15s ease;
	}

	.mode:hover:not(:disabled) {
		color: var(--ui-text-strong);
	}

	.mode--active,
	.mode--active:hover:not(:disabled) {
		color: var(--ui-accent);
	}

	.mode:disabled {
		cursor: default;
	}

	.fields {
		display: flex;
		gap: 10px;
	}

	.field {
		width: 130px;
	}

	.field--grow {
		flex: 1;
		width: auto;
	}

	.icon-row {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.icon-row__switch,
	.core-row {
		flex: 1;
		min-width: 0;
	}

	.icon {
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		border-radius: 9px;
		object-fit: cover;
	}

	.section {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-height: 0;
	}

	.section__head {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
	}

	.label {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
	}

	.tree-box {
		max-height: 260px;
		padding: 4px;
		overflow-y: auto;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.chips {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.chip {
		padding: 5px 12px;
		border: 0;
		border-radius: 999px;
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
		transition: color 0.15s ease;
	}

	.chip:hover:not(:disabled) {
		color: var(--ui-text-strong);
	}

	.chip--active,
	.chip--active:hover:not(:disabled) {
		color: var(--ui-accent);
	}

	.progress {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.progress__text {
		overflow: hidden;
		color: var(--ui-text-soft);
		font-size: 12px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
