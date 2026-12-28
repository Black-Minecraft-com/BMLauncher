<script lang="ts">
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { Check, Download, Plus, RefreshCw } from '@lucide/svelte';
	import Select from '../Select.svelte';
	import { tip } from '../tooltip';
	import Pagination from './Pagination.svelte';
	import FileDownloadButton from './FileDownloadButton.svelte';
	import { categoryName } from './labels';
	import { fitsTarget, formatCount, relativeTime, type InstallTarget } from './types';

	type Version = {
		id: string;
		name: string;
		versionNumber: string;
		versionType: string;
		gameVersions: string[];
		loaders: string[];
		published: string;
		downloads: number;
		fileName: string | null;
		size: number;
	};

	let {
		versions,
		installedVersion = null,
		target = null,
		pickable = false,
		busy = false,
		accent = null,
		fixed = false,
		oninstallversion
	}: {
		versions: readonly Version[];
		installedVersion?: string | null;
		target?: InstallTarget | null;
		pickable?: boolean;
		busy?: boolean;
		accent?: { bg: string; fg: string } | null;
		fixed?: boolean;
		oninstallversion?: (versionId: string) => void;
	} = $props();

	const PER_PAGE = 20;
	const CHANNELS = ['release', 'beta', 'alpha'] as const;
	const dateFormat = new Intl.DateTimeFormat(intlTag(), { day: 'numeric', month: 'long', year: 'numeric' });

	let loader = $state<string | null>(null);
	let game = $state<string | null>(null);
	let channel = $state<string | null>(null);
	let page = $state(1);
	let top = $state<HTMLElement | null>(null);

	function num(v: string): number[] {
		return v.split('.').map((x) => Number.parseInt(x, 10) || 0);
	}

	function newer(a: string, b: string): number {
		const [x, y] = [num(a), num(b)];
		for (let i = 0; i < Math.max(x.length, y.length); i++) if ((x[i] ?? 0) !== (y[i] ?? 0)) return (y[i] ?? 0) - (x[i] ?? 0);
		return 0;
	}

	const releaseRe = /^\d+\.\d+(\.\d+)?$/;
	const locked = $derived(fixed && !!target);
	const loaders = $derived(locked ? [] : [...new Set(versions.flatMap((v) => v.loaders))]);
	const games = $derived(locked ? [] : [...new Set(versions.flatMap((v) => v.gameVersions))].filter((g) => releaseRe.test(g)).sort(newer));
	const channels = $derived(CHANNELS.filter((c) => versions.some((v) => v.versionType === c)));
	const filtered = $derived(
		versions.filter(
			(v) =>
				(!locked || !target || fitsTarget(v, target)) &&
				(!loader || v.loaders.includes(loader)) && (!game || v.gameVersions.includes(game)) && (!channel || v.versionType === channel)
		)
	);
	const pages = $derived(Math.max(1, Math.ceil(filtered.length / PER_PAGE)));
	const shown = $derived(filtered.slice((Math.min(page, pages) - 1) * PER_PAGE, Math.min(page, pages) * PER_PAGE));

	function channelName(c: string): string {
		return t(`project.type.${c === 'beta' || c === 'alpha' ? c : 'release'}`);
	}

	function gamesLabel(list: readonly string[]): string {
		const plain = list.filter((g) => releaseRe.test(g)).sort(newer);
		const all = plain.length ? plain : [...list];
		if (all.length <= 3) return all.join(', ');
		return `${all[all.length - 1]} – ${all[0]}`;
	}

	function setFilter(set: (v: string | null) => void, value: string) {
		set(value || null);
		page = 1;
	}

	function goto(next: number) {
		page = next;
		top?.scrollIntoView({ block: 'start', behavior: 'smooth' });
	}

	function formatDate(iso: string): string {
		const at = Date.parse(iso);
		return Number.isNaN(at) ? '' : dateFormat.format(at);
	}

	function formatSize(bytes: number): string {
		if (!bytes) return '';
		if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} KB`;
		return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
	}
</script>

<div class="wrap" bind:this={top}>
	<div class="filters">
		{#if loaders.length > 1}
			<div class="filter">
				<Select
					value={loader ?? ''}
					options={[{ value: '', label: t('versions.allLoaders') }, ...loaders.map((l) => ({ value: l, label: categoryName(l) }))]}
					label={t('filter.loader')}
					onchange={(v) => setFilter((x) => (loader = x), v)}
				/>
			</div>
		{/if}
		{#if games.length > 1}
			<div class="filter">
				<Select
					value={game ?? ''}
					options={[{ value: '', label: t('versions.allGames') }, ...games.map((g) => ({ value: g, label: g }))]}
					label="Minecraft"
					onchange={(v) => setFilter((x) => (game = x), v)}
				/>
			</div>
		{/if}
		{#if channels.length > 1}
			<div class="filter">
				<Select
					value={channel ?? ''}
					options={[{ value: '', label: t('versions.allChannels') }, ...channels.map((c) => ({ value: c, label: channelName(c) }))]}
					label={t('versions.channel')}
					onchange={(v) => setFilter((x) => (channel = x), v)}
				/>
			</div>
		{/if}
		<span class="count">{t('versions.count', { n: formatCount(filtered.length) })}</span>
	</div>

	{#if shown.length === 0}
		<p class="empty">{t('project.noVersions')}</p>
	{:else}
		<Pagination top page={Math.min(page, pages)} {pages} onpage={goto} />
		<ul class="list ui-glass">
			{#each shown as v (v.id)}
				<li class="ver">
					<span class="ver__type ver__type--{v.versionType}" use:tip={{ text: channelName(v.versionType), side: 'top' }}>
						{channelName(v.versionType).slice(0, 1)}
					</span>
					<div class="ver__main">
						<span class="ver__name" use:tip={{ text: v.name && v.name !== v.versionNumber ? v.name : '', side: 'top' }}>
							{v.versionNumber || v.name}
						</span>
						<span class="ver__chips">
							{#each [...new Set(v.loaders)] as l (l)}<span class="chip chip--loader">{categoryName(l)}</span>{/each}
							{#if v.gameVersions.length}<span class="chip">{gamesLabel(v.gameVersions)}</span>{/if}
						</span>
					</div>
					<span class="ver__meta">
						<span use:tip={{ text: formatDate(v.published), side: 'top' }}>{relativeTime(v.published)}</span>
						<span><Download size={12} /> {formatCount(v.downloads)}</span>
						{#if v.size}<span class="ver__size">{formatSize(v.size)}</span>{/if}
					</span>
					<span class="ver__acts">
						<FileDownloadButton versionId={v.id} fileName={v.fileName} />
						{#if v.id === installedVersion}
							<span class="ver__here" use:tip={{ text: t('versions.hereTip'), side: 'top' }}><Check size={16} /></span>
						{:else if pickable && target && fitsTarget(v, target)}
							<button
								type="button"
								class="ver__pick"
								style:--act-bg={accent?.bg}
								style:--act-fg={accent?.fg}
								disabled={busy}
								aria-label={installedVersion ? t('versions.replaceTip') : t('versions.installTip')}
								use:tip={{ text: installedVersion ? t('versions.replaceTip') : t('versions.installTip'), side: 'top' }}
								onclick={() => oninstallversion?.(v.id)}
							>
								{#if installedVersion}<RefreshCw size={15} />{:else}<Plus size={16} />{/if}
							</button>
						{:else}
							<span class="ver__slot"></span>
						{/if}
					</span>
				</li>
			{/each}
		</ul>
		<Pagination page={Math.min(page, pages)} {pages} onpage={goto} />
	{/if}
</div>

<style>
	.wrap {
		display: flex;
		flex-direction: column;
		gap: 10px;
		scroll-margin-top: 12px;
	}

	.filters {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.filter {
		width: 180px;
	}

	.count {
		margin-left: auto;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.empty {
		margin: 0;
		padding: 24px 0;
		color: var(--ui-text-muted);
		font-size: 13px;
		text-align: center;
	}

	.list {
		display: flex;
		flex-direction: column;
		gap: 2px;
		margin: 0;
		padding: 6px;
		border-radius: var(--ui-radius-lg);
		list-style: none;
	}

	.ver {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 8px 10px;
		border-radius: 8px;
	}

	.ver:hover {
		background: var(--ui-surface-hover);
	}

	.ver__type {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		border-radius: 999px;
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
		font-size: 13px;
		font-weight: 700;
	}

	.ver__type--beta {
		background: color-mix(in srgb, #e0a526 16%, transparent);
		color: #e0a526;
	}

	.ver__type--alpha {
		background: color-mix(in srgb, var(--ui-danger) 14%, transparent);
		color: var(--ui-danger);
	}

	.ver__main {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.ver__name {
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ver__chips {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	.chip {
		padding: 1px 7px;
		border-radius: 999px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.chip--loader {
		color: var(--ui-text);
	}

	.ver__meta {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 12px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.ver__meta span {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}

	.ver__size {
		min-width: 52px;
		justify-content: flex-end;
	}

	.ver__acts {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 4px;
	}

	.ver__here,
	.ver__pick,
	.ver__slot {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
	}

	.ver__here {
		color: var(--ui-accent);
	}

	.ver__pick {
		padding: 0;
		border: 0;
		border-radius: 9px;
		background-color: var(--act-bg, var(--ui-accent));
		box-shadow: var(--ui-sticker-small);
		color: var(--act-fg, var(--ui-on-accent));
		cursor: pointer;
		transition: filter 0.12s ease;
	}

	.ver__pick:hover:not(:disabled) {
		filter: brightness(1.08);
	}

	.ver__pick:disabled {
		opacity: 0.4;
		cursor: default;
	}
</style>
