<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { Play, Server, Users } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { formatCount } from '../../catalog/types';
	import { chosenServerVersion, playServer, serverLauncher, serverPlay } from '../serverPlay.svelte';
	import type { ServerPage } from './serverPage.svelte.ts';
	import VersionPicker from './VersionPicker.svelte';

	let { page, picker = $bindable() }: { page: ServerPage; picker: boolean } = $props();

	const server = $derived(page.server);
	const version = $derived(chosenServerVersion(server));
	const isPack = $derived(server.contentKind === 'modpack' && !!server.packName);
	const playing = $derived(serverPlay.id === server.projectId);
	const blocked = $derived(!!serverPlay.id || serverLauncher.busy);
</script>

<header class="hero ui-glass">
	{#if server.banner}<img class="hero__bg" src={server.banner} alt="" />{/if}
	<div class="hero__row">
		{#if server.iconUrl}
			<img class="hero__icon ui-pic" src={server.iconUrl} alt="" width="84" height="84" />
		{:else}
			<span class="hero__icon hero__icon--empty"><Server size={34} /></span>
		{/if}
		<div class="hero__text">
			<h1 class="hero__name">{server.name}</h1>
			<p class="hero__desc">{server.summary}</p>
			<span class="online"><span class="dot"></span><Users size={14} /> {t('servers.playersNow', { n: server.playersOnline != null ? formatCount(server.playersOnline) : '—' })}</span>
		</div>
		<div class="hero__play">
			<button type="button" class="ui-btn ui-btn--accent ui-ears play" disabled={blocked || !server.address} onclick={() => playServer(server)}><span class="ui-ears__skin" aria-hidden="true"></span>
				{#if playing}<PixelRunner size={18} />{:else}<Play size={18} />{/if}
				{t('common.play')}
			</button>
			{#if isPack}
				<span class="play__note">{t('servers.play.withPack', { name: server.packName ?? '' })}</span>
			{:else if version}
				<VersionPicker {page} {version} {blocked} bind:open={picker} />
			{/if}
		</div>
	</div>
</header>

<style>
	.hero {
		position: relative;
		z-index: 2;
		flex-shrink: 0;
		border-radius: var(--ui-radius-lg);
	}

	.hero__bg {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		border-radius: inherit;
		object-fit: cover;
		opacity: 0.22;
		filter: blur(2px);
	}

	.hero__row {
		position: relative;
		display: flex;
		align-items: center;
		gap: 16px;
		padding: 18px;
	}

	.hero__icon {
		flex-shrink: 0;
		width: 84px;
		height: 84px;
		border-radius: 16px;
		object-fit: cover;
		image-rendering: pixelated;
	}

	.hero__icon--empty {
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--ui-field);
		color: var(--ui-text-muted);
	}

	.hero__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.hero__name {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 22px;
		font-weight: 700;
	}

	.hero__desc {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 14px;
		line-height: 1.45;
	}

	.online {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: #3fcf6e;
		box-shadow: 0 0 0 3px rgb(63 207 110 / 0.18);
	}

	.hero__play {
		display: flex;
		flex-direction: column;
		flex-shrink: 0;
		align-items: stretch;
		gap: 6px;
		width: 190px;
	}

	.play {
		justify-content: center;
		padding: 13px 18px;
		font-size: 16px;
		font-weight: 700;
	}

	.play__note {
		align-self: center;
		padding: 4px 10px;
		border-radius: 999px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		color: var(--ui-text-soft);
		font-size: 12px;
		text-align: center;
		backdrop-filter: blur(8px);
	}
</style>
