<script lang="ts">
	import PixelBar from '#lib/ui/PixelBar.svelte';
	import { partOf } from '#lib/ui/pixelBar.ts';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { onMount } from 'svelte';
	import { slide } from 'svelte/transition';
	import { Check, FolderSearch, RefreshCw } from '@lucide/svelte';
	import Modal from '#lib/ui/Modal.svelte';
	import Select from '#lib/ui/Select.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { errorText } from '#lib/ui/home/describe.ts';
	import { launcherImport as job, type FoundInstance } from './launcherImport.svelte.ts';

	let { onclose }: { onclose: () => void } = $props();

	const LOADER_NAMES: Record<string, string> = { fabric: 'Fabric', quilt: 'Quilt', forge: 'Forge', neoforge: 'NeoForge' };

	const failures = $derived(job.report?.outcomes.filter((o) => o.error && o.error !== 'Отменено') ?? []);
	const succeeded = $derived(new Set(job.report?.outcomes.flatMap((o) => o.rowId ?? [])).size);
	const planted = $derived([...new Set(job.report?.outcomes.flatMap((o) => o.planted) ?? [])]);
	const total = $derived(job.found.length);

	const UNSURE_SHOWN = 3;

	function homeName(home: string): string {
		const cut = home.lastIndexOf('-');
		const loader = LOADER_NAMES[home.slice(cut + 1)];
		return loader ? `${loader} ${home.slice(0, cut)}` : `${t('versions.vanillaName')} ${home}`;
	}

	function unsureNames(item: FoundInstance): string {
		const rest = item.unsure.length - UNSURE_SHOWN;
		const shown = item.unsure.slice(0, UNSURE_SHOWN).join(', ');
		return rest > 0 ? t('import.unsureMore', { names: shown, count: rest }) : shown;
	}

	function version(item: FoundInstance): string {
		if (!item.gameVersion) return t('import.noVersion');
		const loader = item.loader ? LOADER_NAMES[item.loader] ?? item.loader : t('versions.vanillaName');
		return `${loader} · ${item.gameVersion}`;
	}

	function stageText(): string {
		const p = job.progress;
		const name = job.current?.name ?? '';
		if (!p) return t('import.preparing');
		const step = p.total > 1 ? t('import.step', { index: p.index + 1, total: p.total }) : '';
		const text = p.stage === 'copy' ? t('import.copying', { name }) : t('import.loader', { name });
		return step ? `${text} · ${step}` : text;
	}

	async function start() {
		await job.run();
	}

	onMount(() => {
		if (!job.scanned && !job.running) void job.scan();
	});
</script>

<Modal title={t('import.title')} {onclose} wide>
	<PixelSays>
		{#if job.report && !job.running}
			{job.report.cancelled ? t('import.pixel.cancelled', { count: succeeded }) : succeeded > 0 ? t('import.pixel.done', { count: succeeded }) : t('import.pixel.failed')}
		{:else if job.scanning && total === 0}
			{t('import.pixel.searching')}
		{:else if job.scanned && total === 0}
			{t('import.pixel.nothing')}
		{:else}
			{t('import.pixel.intro')}
		{/if}
	</PixelSays>

	{#if job.scanning && total === 0}
		<ul class="list" aria-busy="true">
			{#each [0, 1, 2] as i (i)}
				<li class="ghost"></li>
			{/each}
		</ul>
	{:else if total > 0}
		<div class="scroll">
			{#each job.groups as group (group.launcher)}
				<section class="group">
					<h3 class="group__title">{t(`import.launcher.${group.launcher}`)}</h3>
					<ul class="list">
						{#each group.items as item (item.id)}
							{@const on = job.selected.has(item.id)}
							{@const ok = job.canImport(item)}
							<li>
								<button
									type="button"
									class="item"
									class:item--on={on}
									disabled={!ok || job.running}
									aria-pressed={on}
									title={item.path}
									onclick={() => job.toggle(item)}
								>
									<span class="box" class:box--on={on} aria-hidden="true">{#if on}<Check size={13} strokeWidth={3} />{/if}</span>
									<span class="item__text">
										<span class="item__name">{item.homes.length > 0 ? t('import.unsure') : item.name}</span>
										<span class="item__meta">
											{item.homes.length > 0 ? unsureNames(item) : version(item)}{#if item.mods > 0} · {t('import.mods', { count: item.mods })}{/if}{#if item.worlds > 0} · {t('import.worlds', { count: item.worlds })}{/if}
										</span>
									</span>
									{#if item.imported}
										<span class="tag">{t('import.already')}</span>
									{:else if !ok && item.homes.length === 0}
										<span class="tag tag--warn">{t('import.unknownVersion')}</span>
									{:else if item.versionGuessed}
										<span class="tag">{t('import.guessed')}</span>
									{/if}
								</button>
								{#if item.homes.length > 0 && !item.imported}
									<div class="home">
										<span class="home__label">{t('import.whereTo')}</span>
										<Select
											value={job.places[item.id] ?? null}
											options={item.homes.map((home) => ({ value: home, label: homeName(home) }))}
											placeholder={t('import.choose')}
											label={t('import.whereTo')}
											disabled={job.running}
											onchange={(home) => job.place(item, home)}
										/>
									</div>
								{/if}
							</li>
						{/each}
					</ul>
				</section>
			{/each}
		</div>
	{/if}

	<div class="tools">
		{#if job.canSelectMore && !job.running}
			<button type="button" class="link" onclick={() => job.selectAll()}><Check size={15} /> {t('content.selectAll')}</button>
		{/if}
		<button type="button" class="link" disabled={job.picking || job.running} onclick={() => void job.pickFolder()}>
			<FolderSearch size={15} /> {t('import.pickFolder')}
		</button>
		<button type="button" class="link" disabled={job.scanning || job.running} onclick={() => void job.scan()}>
			<RefreshCw size={14} class={job.scanning ? 'spin' : ''} /> {t('import.rescan')}
		</button>
	</div>

	{#if job.running}
		<div class="progress" transition:slide={{ duration: 160 }}>
			<div class="progress__row">
				<span class="progress__text">{job.cancelling ? t('import.cancelling') : stageText()}</span>
				{#if job.percent !== null}<span class="progress__pct">{job.percent}%</span>{/if}
			</div>
			<PixelBar part={partOf(job.percent)} label={stageText()} state={job.cancelling ? 'paused' : 'run'} />
			<p class="note">{t('import.keepOriginals')}</p>
		</div>
	{/if}

	{#if planted.length > 0 && !job.running}
		<p class="note">{t('import.planted', { names: planted.join(', ') })}</p>
	{/if}

	{#if failures.length > 0 && !job.running}
		<div class="ui-error">
			{#each failures as f (f.id)}
				<div>{t('import.failedOne', { name: f.name, error: errorText(f.error) })}</div>
			{/each}
		</div>
	{/if}

	{#if job.error}
		<div class="ui-error">{job.error}<ProxyFix text={job.error} /></div>
	{/if}

	{#snippet actions()}
		{#if job.running}
			<button type="button" class="ui-btn" onclick={onclose}>{t('import.hide')}</button>
			<button type="button" class="ui-btn" disabled={job.cancelling} onclick={() => void job.cancel()}>{t('common.cancel')}</button>
		{:else}
			<button type="button" class="ui-btn" onclick={onclose}>{t('common.close')}</button>
			<button type="button" class="ui-btn ui-btn--accent" disabled={job.chosen.length === 0} onclick={start}>
				{t('import.run', { count: job.chosen.length })}
			</button>
		{/if}
	{/snippet}
</Modal>

<style>
	.scroll {
		display: flex;
		flex-direction: column;
		gap: 14px;
		max-height: min(46vh, 420px);
		overflow-y: auto;
	}

	.group {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.group__title {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		font-weight: 500;
	}

	.list {
		display: flex;
		flex-direction: column;
		gap: 2px;
		margin: 0;
		padding: 4px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		list-style: none;
	}

	.ghost {
		height: 48px;
		border-radius: 8px;
		background: var(--ui-surface-hover);
		opacity: 0.6;
	}

	.item {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		padding: 8px 10px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		text-align: left;
		cursor: pointer;
		transition: background-color 0.15s ease;
	}

	.item:hover:not(:disabled) {
		background: var(--ui-surface-hover);
	}

	.item:disabled {
		cursor: default;
	}

	.item:disabled:not(.item--on) .item__text {
		opacity: 0.6;
	}

	.box {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 18px;
		height: 18px;
		flex-shrink: 0;
		border-radius: 5px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-on-accent);
		transition: background-color 0.15s ease;
	}

	.box--on {
		background: var(--ui-accent);
		box-shadow: none;
	}

	.item__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.item__name {
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 500;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.item--on .item__name {
		color: var(--ui-accent);
	}

	.item__meta {
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.home {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 2px 10px 10px 40px;
	}

	.home__label {
		flex-shrink: 0;
		color: var(--ui-text-soft);
		font-size: 12px;
	}

	.tag {
		flex-shrink: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.tag--warn {
		color: var(--ui-pixel-fg);
	}

	.tools {
		display: flex;
		flex-wrap: wrap;
		gap: 16px;
	}

	.link {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
		transition: color 0.15s ease;
	}

	.link:hover:not(:disabled) {
		color: var(--ui-accent);
	}

	.link:disabled {
		opacity: 0.5;
		cursor: default;
	}

	.progress {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 10px 12px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.progress__row {
		display: flex;
		gap: 12px;
		font-size: 12px;
	}

	.progress__text {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		color: var(--ui-text-soft);
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.progress__pct {
		color: var(--ui-text-strong);
		font-variant-numeric: tabular-nums;
	}

	.note {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
