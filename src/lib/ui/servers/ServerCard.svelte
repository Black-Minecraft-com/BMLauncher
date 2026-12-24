<script lang="ts">
	const PIC_TILTS = [-3, 2.5, -1.5, 3.5, -2.5, 1.5, -4, 2];
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { has, intlTag, t } from '#lib/i18n/index.svelte.ts';
	import { Check, Copy, Globe, Layers, Play, Server, Users } from '@lucide/svelte';
	import { categoryName } from '../catalog/labels';
	import { formatCount } from '../catalog/types';
	import { tip } from '../tooltip';
	import { serverCategoryIcon } from './serverMeta';
	import { installedServerVersion, playServer, serverLauncher, serverPlay, serverVersion } from './serverPlay.svelte';
	import { languageName, type ServerHit } from './types';

	let { server, index = 0, onview }: { server: ServerHit; index?: number; onview?: () => void } = $props();

	let copied = $state(false);
	let timer: ReturnType<typeof setTimeout> | undefined;

	const intl = $derived(intlTag());
	const langs = $derived(server.languages.slice(0, 3).map((l) => languageName(l, intl)));
	const cats = $derived([...new Set(server.categories)].slice(0, 3));
	const version = $derived(installedServerVersion(server) ?? serverVersion(server));
	const playing = $derived(serverPlay.id === server.projectId);
	const blocked = $derived(!!serverPlay.id || serverLauncher.busy);

	async function copy() {
		if (!server.address) return;
		try {
			await navigator.clipboard.writeText(server.address);
			copied = true;
			clearTimeout(timer);
			timer = setTimeout(() => (copied = false), 1600);
		} catch {
			copied = false;
		}
	}

	function open(e: MouseEvent) {
		if ((e.target as HTMLElement).closest('button, a')) return;
		onview?.();
	}

	function openKey(e: KeyboardEvent) {
		if (e.target !== e.currentTarget) return;
		if (e.key === 'Enter' || e.key === ' ') {
			e.preventDefault();
			onview?.();
		}
	}
</script>

<div
	class="card ui-glass"
	role="button"
	tabindex="0"
	style:animation-delay={`${Math.min(index, 12) * 30}ms`}
	onclick={open}
	onkeydown={openKey}
>
	{#if server.iconUrl}
		<img class="card__icon ui-pic" style:--tilt={`${PIC_TILTS[index % PIC_TILTS.length]}deg`} src={server.iconUrl} alt="" width="64" height="64" loading="lazy" />
	{:else}
		<span class="card__icon card__icon--empty ui-pic" style:--tilt={`${PIC_TILTS[index % PIC_TILTS.length]}deg`}><Server size={26} /></span>
	{/if}

	<div class="card__main">
		<div class="card__titles">
			<h3 class="card__name">{server.name}</h3>
			<span class="online"><span class="dot"></span><Users size={13} /> {server.playersOnline != null ? formatCount(server.playersOnline) : '—'}</span>
		</div>
		<p class="card__desc">{server.summary}</p>
		<div class="card__tags">
			{#if server.contentKind === 'modpack' && server.packName}
				<span class="tag tag--pack"><Layers size={12} /> {server.packName}</span>
			{:else if version}
				<span class="tag">{version}</span>
			{/if}
			{#if server.region}
				<span class="tag"><Globe size={12} /> {has(`server.region.${server.region}`) ? t(`server.region.${server.region}`) : server.region}</span>
			{/if}
			{#if langs.length}<span class="tag">{langs.join(', ')}</span>{/if}
			{#each cats as c (c)}
				<span class="tag">
					{#if serverCategoryIcon(c)}<span class="tag__icon">{@html serverCategoryIcon(c)}</span>{/if}
					{categoryName(c)}
				</span>
			{/each}
		</div>
	</div>

	<div class="card__side">
		<button type="button" class="ui-btn ui-btn--accent play" disabled={blocked || !server.address} onclick={() => playServer(server)}>
			{#if playing}<PixelRunner size={16} />{:else}<Play size={16} />{/if}
			{t('common.play')}
		</button>
		{#if server.address}
			<button type="button" class="address" onclick={copy} use:tip={{ text: copied ? t('servers.copied') : t('server.copyAddress'), side: 'top' }}>
				<span class="address__text">{server.address}</span>
				{#if copied}<Check size={12} class="address__ico address__ico--ok" />{:else}<Copy size={12} class="address__ico" />{/if}
			</button>
		{/if}
	</div>
</div>

<style>
	.card {
		display: flex;
		align-items: center;
		gap: 14px;
		padding: 14px;
		border-radius: var(--ui-radius-lg);
		cursor: pointer;
		animation: card-in 0.28s ease both;
		transition: background-color 0.15s ease;
	}

	.card:hover {
		background: var(--ui-surface-hover);
	}

	.card:focus,
	.card:focus-visible {
		outline: none;
	}

	@keyframes card-in {
		from {
			opacity: 0;
			transform: translateY(6px);
		}
	}

	.card__icon {
		flex-shrink: 0;
		width: 64px;
		height: 64px;
		border-radius: 14px;
		object-fit: cover;
		image-rendering: pixelated;
	}

	.card__icon--empty {
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--ui-field);
		color: var(--ui-text-muted);
	}

	.card__main {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.card__titles {
		display: flex;
		align-items: center;
		gap: 10px;
		min-width: 0;
	}

	.card__name {
		margin: 0;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 15px;
		font-weight: 700;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.online {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 5px;
		color: var(--ui-text-soft);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
	}

	.dot {
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: #3fcf6e;
		box-shadow: 0 0 0 3px rgb(63 207 110 / 0.18);
	}

	.card__desc {
		display: -webkit-box;
		margin: 0;
		overflow: hidden;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.4;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
	}

	.card__tags {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
		margin-top: 2px;
	}

	.tag {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding: 2px 8px;
		border-radius: 999px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font-size: 11px;
	}

	.tag--pack {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}

	.tag__icon {
		display: inline-flex;
		width: 12px;
		height: 12px;
	}

	.tag__icon :global(svg) {
		width: 100%;
		height: 100%;
	}

	.card__side {
		display: flex;
		flex-direction: column;
		flex-shrink: 0;
		align-items: stretch;
		gap: 6px;
		width: 150px;
	}

	.play {
		justify-content: center;
		padding: 10px 14px;
		font-size: 14px;
		font-weight: 700;
	}

	.address {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-width: 0;
		padding: 4px 6px;
		border: 0;
		border-radius: 7px;
		background: transparent;
		color: var(--ui-text-muted);
		font: inherit;
		font-family: ui-monospace, 'Cascadia Code', Consolas, monospace;
		font-size: 11px;
		cursor: pointer;
	}

	.address:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.address__text {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.address :global(.address__ico) {
		flex-shrink: 0;
	}

	.address :global(.address__ico--ok) {
		color: var(--ui-accent);
	}
</style>
