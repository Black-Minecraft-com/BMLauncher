<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import FoldTitle from '#lib/ui/FoldTitle.svelte';
	import { libraryFold } from '#lib/ui/library/libraryFold.svelte.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { flip } from 'svelte/animate';
	import { slide } from 'svelte/transition';
	import { Boxes, Layers, Pin, PinOff, Play, Server, Users, X } from '@lucide/svelte';
	import { appHref } from '#lib/navigateApp.ts';
	import { formatCount } from '../catalog/types';
	import { tip } from '../tooltip';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import { isLinkServer, recentServers, sameAddress } from '../servers/recentServers.svelte';
	import { installedServerVersion, playOnRow, playServer, serverLauncher, serverPlay, serverVersion } from '../servers/serverPlay.svelte';
	import { displayName, formatLastPlayed, splitVersionId } from './describe';
	import Modal from '../Modal.svelte';
	import type { RecentServer } from '../servers/recentServers.svelte';

	type HomeRow = { rowId: string; kind: string; label: string; sourceVersionId: string; lastPlayed: number | null };
	type Joined = { name: string; address: string; at: number; icon: string | null };
	type Entry = { kind: 'saved'; item: RecentServer; at: number } | { kind: 'joined'; join: Joined; at: number };

	let { limit = 4, disabled = false, row = null }: { limit?: number; disabled?: boolean; row?: HomeRow | null } = $props();

	let joins = $state<Joined[]>([]);

	$effect(() => {
		const id = row?.rowId;
		void row?.lastPlayed;
		joins = [];
		if (!id || !isTauriAvailable()) return;
		let alive = true;
		invoke<Joined[]>('instance_recent_servers', { rowId: id, limit: 3 })
			.then((list) => {
				if (alive) joins = list;
			})
			.catch(() => undefined);
		return () => {
			alive = false;
		};
	});

	const items = $derived.by((): Entry[] => {
		const saved = recentServers.list.map((item): Entry => ({ kind: 'saved', item, at: item.lastPlayed }));
		const extra = joins
			.filter((j) => !recentServers.list.some((r) => sameAddress(r.server.address, j.address)))
			.slice(0, 2)
			.map((join): Entry => ({ kind: 'joined', join, at: join.at * 1000 }));
		const pinned = saved.filter((e) => e.kind === 'saved' && e.item.pinned);
		const rest = [...saved.filter((e) => e.kind === 'saved' && !e.item.pinned), ...extra].sort((a, b) => b.at - a.at);
		return [...pinned, ...rest].slice(0, limit);
	});
	let forgetting = $state<RecentServer | null>(null);
	let copied = $state<string | null>(null);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	async function copyAddress(e: Event, address: string) {
		e.preventDefault();
		e.stopPropagation();
		try {
			await navigator.clipboard.writeText(address);
			copied = address;
			clearTimeout(copyTimer);
			copyTimer = setTimeout(() => (copied = null), 1600);
		} catch {
			copied = null;
		}
	}

	function copyKey(e: KeyboardEvent, address: string) {
		if (e.key === 'Enter' || e.key === ' ') void copyAddress(e, address);
	}

	function confirmForget() {
		if (forgetting) recentServers.forget(forgetting.server.projectId);
		forgetting = null;
	}

	const blocked = $derived(disabled || !!serverPlay.id || serverLauncher.busy);
</script>

{#if items.length > 0}
	<section class="servers">
		<div class="servers__head">
			<h2><FoldTitle key="home:servers" label={t('home.servers')} place="Главная" /></h2>
			<a href={appHref('/servers')}>{t('home.allServers')}</a>
		</div>
		{#if !libraryFold.isFolded('home:servers')}
		<ul class="servers__list">
			{#each items as e, i (e.kind === 'saved' ? e.item.server.projectId : `joined:${e.join.address}`)}
				<li class="row" style:animation-delay={`${i * 35}ms`} animate:flip={{ duration: 200 }} out:slide={{ duration: 180 }}>
					{#if e.kind === 'saved'}
						{@const item = e.item}
						{@const s = item.server}
						{@const version = installedServerVersion(s) ?? serverVersion(s)}
						<svelte:element this={isLinkServer(s.projectId) ? 'span' : 'a'} class="row__link" href={isLinkServer(s.projectId) ? undefined : appHref(`/servers?open=${encodeURIComponent(s.projectId)}`)}>
							{#if s.iconUrl}
								<img class="row__icon" src={s.iconUrl} alt="" width="48" height="48" />
							{:else}
								<span class="row__icon row__icon--empty"><Server size={22} /></span>
							{/if}
							<span class="row__info">
								<span class="row__name">
									{#if s.address}
										<span
											class="row__copy"
											role="button"
											tabindex="0"
											onclick={(ev) => copyAddress(ev, s.address)}
											onkeydown={(ev) => copyKey(ev, s.address)}
											use:tip={{ text: copied === s.address ? t('servers.copied') : t('home.copyAsk'), side: 'top' }}>{s.name}</span
										>
									{:else}
										{s.name}
									{/if}
									{#if item.pinned}<Pin size={12} class="row__pinned" />{/if}
								</span>
								<span class="row__meta">
									<span class="online"><span class="dot" class:dot--off={s.playersOnline == null}></span><Users size={12} /> {s.playersOnline != null ? formatCount(s.playersOnline) : '—'}</span>
									{#if s.contentKind === 'modpack' && s.packName}
										<span class="row__sep">·</span><span class="row__pack"><Layers size={12} /> {s.packName}</span>
									{:else if version}
										<span class="row__sep">·</span>{version}
									{/if}
									<span class="row__sep">·</span>{formatLastPlayed(Math.floor(item.lastPlayed / 1000))}
								</span>
							</span>
						</svelte:element>
						<div class="row__tools">
							<button
								type="button"
								class="ui-icon-btn"
								class:row__tool--on={item.pinned}
								aria-label={item.pinned ? t('home.serverUnpin') : t('home.serverPin')}
								use:tip={{ text: item.pinned ? t('home.serverUnpin') : t('home.serverPin'), side: 'top' }}
								onclick={() => recentServers.togglePin(s.projectId)}
							>
								{#if item.pinned}<PinOff size={16} />{:else}<Pin size={16} />{/if}
							</button>
							<button
								type="button"
								class="ui-icon-btn"
								aria-label={t('home.serverForget')}
								use:tip={{ text: t('home.serverForget'), side: 'top' }}
								onclick={() => (forgetting = item)}
							>
								<X size={16} />
							</button>
						</div>
						<button type="button" class="ui-btn ui-btn--accent row__play" disabled={blocked || !s.address} onclick={() => playServer(s)}>
							{#if serverPlay.id === s.projectId}<PixelRunner size={15} />{:else}<Play size={15} />{/if}
							{t('common.play')}
						</button>
					{:else}
						{@const j = e.join}
						<span class="row__link">
							{#if j.icon}
								<img class="row__icon" src={j.icon} alt="" width="48" height="48" />
							{:else}
								<span class="row__icon row__icon--empty"><Server size={22} /></span>
							{/if}
							<span class="row__info">
								<span class="row__name">
									<span
										class="row__copy"
										role="button"
										tabindex="0"
										onclick={(ev) => copyAddress(ev, j.address)}
										onkeydown={(ev) => copyKey(ev, j.address)}
										use:tip={{ text: copied === j.address ? t('servers.copied') : t('home.copyAsk'), side: 'top' }}>{j.name}</span
									>
								</span>
								<span class="row__meta">
									<span class="row__pack"><Boxes size={12} /> {row ? displayName(row) : ''}</span>
									{#if j.name !== j.address}<span class="row__sep">·</span>{j.address}{/if}
									<span class="row__sep">·</span>{formatLastPlayed(j.at)}
								</span>
							</span>
						</span>
						<button
							type="button"
							class="ui-btn ui-btn--accent row__play"
							disabled={blocked || !row}
							onclick={() => row && playOnRow(row.rowId, j.name, j.address, splitVersionId(row.sourceVersionId).game)}
						>
							{#if serverPlay.id === `row:${j.address}`}<PixelRunner size={15} />{:else}<Play size={15} />{/if}
							{t('common.play')}
						</button>
					{/if}
				</li>
			{/each}
		</ul>
		{/if}
	</section>
{/if}

{#if forgetting}
	<Modal title={t('home.serverForgetTitle')} onclose={() => (forgetting = null)}>
		<p>{t('home.serverForgetText', { name: forgetting.server.name })}</p>
		{#snippet actions()}
			<button type="button" class="ui-btn" onclick={() => (forgetting = null)}>{t('common.cancel')}</button>
			<button type="button" class="ui-btn ui-btn--danger" onclick={confirmForget}>{t('home.serverForgetYes')}</button>
		{/snippet}
	</Modal>
{/if}

<style>
	.servers__head {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		margin-bottom: 10px;
	}

	.servers__head h2 {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 18px;
		font-weight: 700;
	}

	.servers__head a {
		color: var(--ui-text-muted);
		font-size: 13px;
		text-decoration: none;
	}

	.servers__head a:hover {
		color: var(--ui-accent);
	}

	.servers__list {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.row {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 10px 12px;
		border-radius: 12px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		animation: row-in 0.25s ease both;
		transition: background-color 0.15s ease;
	}

	.row:hover {
		background: var(--ui-surface-hover);
	}

	.row__link {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 12px;
		min-width: 0;
		color: inherit;
		text-decoration: none;
	}

	.row__icon {
		width: 48px;
		height: 48px;
		flex-shrink: 0;
		border: 2px solid var(--ui-ink);
		border-radius: 12px;
		background: var(--ui-pixel-card);
		box-shadow: var(--icon-x, 3px) 3px 0 var(--ui-ink);
		object-fit: cover;
		image-rendering: pixelated;
		transform: rotate(var(--icon-tilt, 3deg));
		transition: transform 0.25s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.row:nth-child(3n + 2) .row__icon {
		--icon-tilt: -3deg;
		--icon-x: -3px;
	}

	.row:nth-child(3n) .row__icon {
		--icon-tilt: 1.5deg;
		--icon-x: 2px;
	}

	.row:hover .row__icon {
		transform: rotate(calc(var(--icon-tilt, 3deg) * -1)) scale(1.06);
	}

	:global(:root.ui-straight) .row__icon {
		transform: none;
	}

	.row__icon--empty {
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--ui-accent);
	}

	.row__info {
		display: flex;
		flex-direction: column;
		gap: 3px;
		min-width: 0;
	}

	.row__name {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
		text-overflow: ellipsis;
		white-space: nowrap;
		transition: color 0.12s ease;
	}

	.row__copy {
		overflow: hidden;
		text-overflow: ellipsis;
		cursor: pointer;
	}

	.row__copy:hover {
		color: var(--ui-accent);
	}

	.row__link:hover .row__name {
		color: var(--ui-accent);
	}

	.row :global(.row__pinned) {
		flex-shrink: 0;
		color: var(--ui-accent);
	}

	.row__meta {
		display: flex;
		align-items: center;
		gap: 5px;
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 12px;
		white-space: nowrap;
	}

	.row__sep {
		opacity: 0.6;
	}

	.row__pack {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.online {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 5px;
		color: var(--ui-text-soft);
		font-variant-numeric: tabular-nums;
	}

	.dot {
		width: 7px;
		height: 7px;
		border-radius: 50%;
		background: #3fcf6e;
		box-shadow: 0 0 0 3px rgb(63 207 110 / 0.18);
	}

	.dot--off {
		background: var(--ui-text-muted);
		box-shadow: none;
	}

	.row__tools {
		display: flex;
		flex-shrink: 0;
		gap: 2px;
		color: var(--ui-text-muted);
		opacity: 0;
		transition: opacity 0.15s ease;
	}

	.row:hover .row__tools,
	.row:focus-within .row__tools {
		opacity: 1;
	}

	.row__tool--on {
		color: var(--ui-accent);
	}

	.row__play {
		flex-shrink: 0;
		padding: 8px 16px;
		font-weight: 600;
	}

	@keyframes row-in {
		from {
			opacity: 0;
			transform: translateY(6px);
		}
		to {
			opacity: 1;
			transform: none;
		}
	}
</style>
