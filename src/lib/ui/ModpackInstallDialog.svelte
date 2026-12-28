<script lang="ts">
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { onMount } from 'svelte';
	import { Check, Download, HardDrive } from '@lucide/svelte';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { createHomeScreen } from '#lib/packages/home/index.ts';
	import Modal from './Modal.svelte';
	import { errorText } from './home/describe';
	import { packInBackground } from './packInBackground';
	import { tip } from './tooltip';

	type PackVersion = {
		id: string;
		name: string;
		versionNumber: string;
		versionType: string;
		gameVersions: string[];
		loaders: string[];
		published: string;
	};
	type Readiness = 'ready' | 'minecraft' | 'none';

	let {
		projectId,
		title,
		icon = null,
		games: wantedGames = [],
		loaders: wantedLoaders = [],
		onclose,
		oninstalled
	}: {
		projectId: string;
		title: string;
		icon?: string | null;
		games?: string[];
		loaders?: string[];
		onclose: () => void;
		oninstalled?: () => void;
	} = $props();

	const screen = createHomeScreen();
	const LOADER_NAMES: Record<string, string> = {
		fabric: 'Fabric',
		quilt: 'Quilt',
		forge: 'Forge',
		neoforge: 'NeoForge'
	};
	const COLLAPSED = 12;
	const dateFormat = new Intl.DateTimeFormat(intlTag(), { day: 'numeric', month: 'short', year: 'numeric' });

	let versions = $state<PackVersion[]>([]);
	let installed = $state(new Set<string>());
	let loading = $state(true);
	let error = $state<string | null>(null);
	let game = $state<string | null>(null);
	let packVersionId = $state<string | null>(null);
	let showAll = $state(false);
	let customName = $state<string | null>(null);

	function compareMc(a: string, b: string): number {
		const pa = a.split(/[.-]/).map((x) => Number.parseInt(x, 10));
		const pb = b.split(/[.-]/).map((x) => Number.parseInt(x, 10));
		for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
			const x = Number.isNaN(pa[i]) ? -1 : (pa[i] ?? 0);
			const y = Number.isNaN(pb[i]) ? -1 : (pb[i] ?? 0);
			if (x !== y) return y - x;
		}
		return b.localeCompare(a);
	}

	function loaderOf(v: PackVersion): string | null {
		return ['neoforge', 'forge', 'quilt', 'fabric'].find((l) => v.loaders.includes(l)) ?? null;
	}

	function launchId(gameVersion: string, loader: string | null): string {
		return loader ? `${gameVersion}-${loader}` : gameVersion;
	}

	function readiness(gameVersion: string): Readiness {
		const loaders = new Set(versions.filter((v) => v.gameVersions.includes(gameVersion)).map(loaderOf));
		for (const l of loaders) if (installed.has(launchId(gameVersion, l))) return 'ready';
		return installed.has(gameVersion) ? 'minecraft' : 'none';
	}

	const games = $derived(
		[...new Set(versions.flatMap((v) => v.gameVersions))].sort(compareMc)
	);
	const visibleGames = $derived.by(() => {
		if (showAll || games.length <= COLLAPSED) return games;
		const head = games.slice(0, COLLAPSED);
		return game && !head.includes(game) ? [...head, game] : head;
	});
	const packVersions = $derived(
		game
			? versions
					.filter((v) => v.gameVersions.includes(game!))
					.sort((a, b) => b.published.localeCompare(a.published))
			: []
	);
	const defaultName = $derived(game ? `${title} (${game})` : title);
	const instanceName = $derived(customName ?? defaultName);
	const chosen = $derived(packVersions.find((v) => v.id === packVersionId) ?? null);
	const chosenLoader = $derived(chosen ? loaderOf(chosen) : null);
	const summary = $derived.by(() => {
		if (!chosen || !game) return '';
		const id = launchId(game, chosenLoader);
		const loaderName = chosenLoader ? LOADER_NAMES[chosenLoader] : null;
		if (installed.has(id)) return loaderName ? t('modpack.summary.haveWithLoader', { game, loader: loaderName }) : t('modpack.summary.have', { game });
		if (installed.has(game))
			return loaderName ? t('modpack.summary.haveGame', { game, loader: loaderName }) : t('modpack.summary.haveGameOnly', { game });
		return loaderName ? t('modpack.summary.allWithLoader', { game, loader: loaderName }) : t('modpack.summary.all', { game });
	});

	function pickGame(next: string) {
		game = next;
		const list = versions
			.filter((v) => v.gameVersions.includes(next))
			.sort((a, b) => b.published.localeCompare(a.published));
		const fitting = list.filter((v) => wantedLoaders.some((l) => v.loaders.includes(l)));
		const best = fitting.length ? fitting : list;
		packVersionId = (best.find((v) => v.versionType === 'release') ?? best[0])?.id ?? null;
	}

	function defaultGame(): string | null {
		return (
			games.find((g) => wantedGames.includes(g)) ??
			games.find((g) => readiness(g) === 'ready') ??
			games.find((g) => readiness(g) === 'minecraft') ??
			games[0] ??
			null
		);
	}

	function install() {
		if (!chosen) return;
		void packInBackground({ projectId, title, versionId: chosen.id, name: instanceName.trim() || null }, {
			icon,
			about: [game, chosenLoader && LOADER_NAMES[chosenLoader], chosen.versionNumber || chosen.name].filter(Boolean).join(' · '),
			installed: oninstalled
		});
		onclose();
	}

	function formatDate(iso: string): string {
		const d = new Date(iso);
		return Number.isNaN(d.getTime()) ? '' : dateFormat.format(d);
	}

	onMount(() => {
		void (async () => {
			try {
				const [list, ids] = await Promise.all([
					invoke<PackVersion[]>('modpack_versions', { projectId }),
					screen.installedVersionIds().catch(() => [] as string[])
				]);
				versions = list;
				installed = new Set(ids);
				const g = defaultGame();
				if (g) pickGame(g);
			} catch (e) {
				error = errorText(e);
			} finally {
				loading = false;
			}
		})();
	});
</script>

<Modal title={t('modpack.title', { title })} {onclose} wide>
	{#if loading}
		<p class="muted">{t('modpack.loading')}</p>
	{:else if versions.length === 0}
		<p class="muted">{t('modpack.noVersions')}</p>
	{:else}
		<section>
			<h3 class="label">{t('modpack.gameVersion')}</h3>
			<div class="chips">
				{#each visibleGames as g (g)}
					{@const state = readiness(g)}
					<button
						type="button"
						class="chip"
						class:chip--active={game === g}
						use:tip={{ side: 'top', text: state === 'ready'
							? t('modpack.readyTip')
							: state === 'minecraft'
								? t('modpack.minecraftTip')
								: '' }}
						onclick={() => pickGame(g)}
					>
						{g}
						{#if state === 'ready'}
							<Check size={13} class="chip__mark" />
						{:else if state === 'minecraft'}
							<HardDrive size={12} class="chip__mark chip__mark--soft" />
						{/if}
					</button>
				{/each}
				{#if games.length > COLLAPSED}
					<button type="button" class="chip chip--more" onclick={() => (showAll = !showAll)}>
						{showAll ? t('common.collapse') : t('common.more', { n: games.length - COLLAPSED })}
					</button>
				{/if}
			</div>
			<p class="legend">
				<span><Check size={12} /> {t('modpack.legendReady')}</span>
				<span><HardDrive size={12} /> {t('modpack.legendMinecraft')}</span>
			</p>
		</section>

		{#if packVersions.length > 0}
			<section>
				<h3 class="label">{t('modpack.packVersion')}</h3>
				<ul class="list">
					{#each packVersions as v (v.id)}
						<li>
							<button
								type="button"
								class="item"
								class:item--active={packVersionId === v.id}
								onclick={() => (packVersionId = v.id)}
							>
								<span class="item__name">{v.versionNumber || v.name}</span>
								{#if loaderOf(v)}<span class="item__loader">{LOADER_NAMES[loaderOf(v)!]}</span>{/if}
								{#if v.versionType !== 'release'}<span class="item__tag">{v.versionType === 'beta' ? t('modpack.beta') : t('modpack.alpha')}</span>{/if}
								<span class="item__date">{formatDate(v.published)}</span>
							</button>
						</li>
					{/each}
				</ul>
			</section>
		{/if}

		{#if chosen}
			<section>
				<h3 class="label">{t('modpack.instanceName')}</h3>
				<input
					class="ui-input"
					type="text"
					maxlength="120"
					value={instanceName}
					oninput={(e) => (customName = e.currentTarget.value)}
				/>
			</section>
		{/if}

		{#if summary}
			<p class="summary">{summary}</p>
		{/if}
	{/if}

	{#if error}
		<div class="ui-error">{error}<ProxyFix text={error} /></div>
	{/if}

	{#snippet actions()}
		<button type="button" class="ui-btn" onclick={onclose}>{t('common.cancel')}</button>
		<button type="button" class="ui-btn ui-btn--accent" disabled={!chosen} onclick={install}>
			<Download size={15} />
			{t('common.install')}
		</button>
	{/snippet}
</Modal>

<style>
	section {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.label {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
	}

	.muted {
		margin: 0;
		color: var(--ui-text-muted);
	}

	.chips {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.chip {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 5px 10px;
		border: 0;
		border-radius: 999px;
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		font-variant-numeric: tabular-nums;
		cursor: pointer;
	}

	.chip:hover {
		background: color-mix(in srgb, var(--ui-chip) 92%, #fff);
		color: var(--ui-text-strong);
	}

	.chip--active,
	.chip--active:hover {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}

	.chip--more {
		color: var(--ui-text-muted);
	}

	.chip :global(.chip__mark) {
		color: var(--ui-accent);
	}

	.chip :global(.chip__mark--soft) {
		color: var(--ui-text-muted);
	}

	.legend {
		display: flex;
		gap: 16px;
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.legend span {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}

	.list {
		max-height: 190px;
		margin: 0;
		padding: 4px;
		overflow-y: auto;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		list-style: none;
	}

	.item {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 7px 10px;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
	}

	.item:hover {
		background: var(--ui-surface-hover);
	}

	.item--active,
	.item--active:hover {
		background: var(--ui-accent-tint);
		color: var(--ui-text-strong);
	}

	.item__loader,
	.item__tag {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.item__tag {
		color: var(--ui-pixel-fg);
	}

	.item__date {
		margin-left: auto;
		color: var(--ui-text-muted);
		font-size: 12px;
		white-space: nowrap;
	}

	.summary {
		margin: 0;
		padding: 10px 12px;
		border-radius: var(--ui-radius);
		background: var(--ui-accent-tint);
		color: var(--ui-text);
	}
</style>
