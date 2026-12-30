<script lang="ts">
	import { onMount } from 'svelte';
	import { convertFileSrc } from '@tauri-apps/api/core';
	import { ArrowLeft, ArrowRight, Check, FileDown, Globe, Music, RefreshCw, Trash2, TriangleAlert } from '@lucide/svelte';
	import { i18n, t } from '#lib/i18n/index.svelte.ts';
	import { readSong, type Song } from '#lib/music/songs.ts';
	import { relativeTime } from '#lib/ui/catalog/types.ts';
	import { displayName, errorText, splitVersionId } from '#lib/ui/home/describe.ts';
	import { library } from '#lib/ui/library.svelte.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import Select from '#lib/ui/Select.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { World } from '../bosses/api.ts';
	import CopyLine from '../CopyLine.svelte';
	import { songsApi } from './api.ts';
	import { MENU, pagesOf, type Words } from './pack.ts';
	import SongPlan from './SongPlan.svelte';

	let { song, onclose }: { song: Song; onclose: () => void } = $props();

	type Way = 'world' | 'file' | 'plan';
	type Home = { rowId: string; build: string; version: string; world: World };

	let way = $state<Way>('world');
	let versions = $state.raw<string[]>([]);
	let version = $state('');
	let homes = $state.raw<Home[] | null>(null);
	let home = $state.raw<Home | null>(null);
	let inside = $state.raw<Song[]>([]);
	let open = $state(false);
	let ready = $state(false);
	let busy = $state(false);
	let done = $state<'put' | 'gone' | null>(null);
	let error = $state<string | null>(null);
	let file = $state<string | null>(null);

	const mine = $derived(inside.some((s) => s.id === song.id));
	const ways = $derived((['world', 'file', 'plan'] as Way[]).map((id) => ({ id, label: t(id === 'plan' ? 'songs.plan' : `recipes.way.${id}`) })));

	const words = (): Words => ({
		about: t('songs.game.about'),
		title: t('songs.game.title'),
		build: t('songs.game.build'),
		play: t('songs.game.play'),
		remove: t('songs.game.remove'),
		hush: t('songs.game.hush'),
		busy: t('songs.game.busy'),
		built: t('songs.game.built'),
		far: t('songs.game.far')
	});

	onMount(async () => {
		try {
			versions = (await songsApi.versions()).map((v) => v.id);
			version = versions[0] ?? '';
			const rows = library.rows.map((row) => ({ row, game: splitVersionId(row.sourceVersionId).game })).filter(({ game }) => versions.includes(game));
			const found = await Promise.all(
				rows.map(async ({ row, game }) => {
					const worlds = await songsApi.worlds(row.rowId).catch(() => []);
					return worlds.map((world) => ({ rowId: row.rowId, build: displayName(row), version: game, world }));
				})
			);
			homes = found.flat().sort((a, b) => (b.world.modified ?? 0) - (a.world.modified ?? 0));
		} catch (e) {
			homes = [];
			error = errorText(e);
		}
	});

	async function look() {
		if (!home) return;
		error = null;
		try {
			const now = await songsApi.world(home.rowId, home.world.folder);
			const songs = (now.book as { songs?: unknown } | null)?.songs;
			inside = Array.isArray(songs) ? songs.map(readSong).filter((s): s is Song => !!s?.id) : [];
			open = now.open;
			ready = true;
		} catch (e) {
			error = errorText(e);
		}
	}

	function enter(next: Home) {
		home = next;
		inside = [];
		ready = false;
		done = null;
		void look();
	}

	function leave() {
		home = null;
		done = null;
		error = null;
	}

	async function write(songs: Song[], how: 'put' | 'gone') {
		if (!home || busy) return;
		busy = true;
		error = null;
		done = null;
		try {
			await songsApi.put(home.rowId, home.world.folder, pagesOf(await songsApi.kit(home.version, i18n.locale), songs, words()));
			await look();
			done = how;
		} catch (e) {
			error = errorText(e);
			await songsApi.world(home.rowId, home.world.folder).then((now) => (open = now.open), () => undefined);
		} finally {
			busy = false;
		}
	}

	const put = () => write(mine ? inside.map((s) => (s.id === song.id ? song : s)) : [...inside, song], 'put');

	async function toFile() {
		if (busy) return;
		busy = true;
		error = null;
		try {
			file = await songsApi.file(song.name, pagesOf(await songsApi.kit(version, i18n.locale), [song], words()));
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
</script>

{#snippet call()}
	<h3>{t('songs.take.how')}</h3>
	<ol>
		<li>{t('songs.take.jukebox')}</li>
		<li>{t('songs.take.menu')}</li>
		<li>{t('songs.take.build')}</li>
	</ol>
	<p class="note">{t('songs.take.command')}</p>
	<div class="line"><CopyLine text={MENU} /></div>
{/snippet}

<Modal title={t('banners.take')} wide {onclose}>
	<div class="ways"><Segments items={ways} value={way} label={t('recipes.way')} onpick={(next) => (way = next)} /></div>

	{#if error}<div class="ui-error" role="alert">{error}</div>{/if}

	{#if way === 'plan'}
		<SongPlan {song} />
	{:else if homes && !versions.length}
		<p class="lead">{t('songs.take.noGame')}</p>
	{:else if way === 'file'}
		<div class="pick"><Select value={version} options={versions.map((v) => ({ value: v, label: `Minecraft ${v}` }))} label={t('banners.version')} onchange={(v) => { version = v; file = null; }} /></div>
		<ol>
			<li>{t('songs.take.save')}</li>
			<li>{t('recipes.file.put')}</li>
			<li>{t('recipes.file.start')}</li>
		</ol>
		<div class="foot">
			<button type="button" class="ui-btn ui-btn--accent big" disabled={busy || !version} onclick={() => void toFile()}><FileDown size={17} />{t('recipes.file.button')}</button>
			{#if file}<span class="path">{file}</span>{/if}
		</div>
		{#if file}{@render call()}{/if}
	{:else if !home}
		{#if homes?.length}
			<p class="lead">{t('songs.take.pick')}</p>
			<ul class="worlds">
				{#each homes as one (`${one.rowId}/${one.world.folder}`)}
					<li>
						<button type="button" class="world" onclick={() => enter(one)}>
							{#if one.world.hasIcon}
								<img src={convertFileSrc(`${one.rowId}/saves/${one.world.folder}/icon.png`, 'blau-img')} alt="" width="44" height="44" />
							{:else}
								<span class="world__blank"><Globe size={20} /></span>
							{/if}
							<span class="world__text">
								<b>{one.world.folder}</b>
								<span>{one.build}{#if one.world.modified}{' · '}{t('instance.worlds.played', { when: relativeTime(new Date(one.world.modified * 1000).toISOString()) })}{/if}</span>
							</span>
							<ArrowRight size={18} />
						</button>
					</li>
				{/each}
			</ul>
		{:else if homes}
			<p class="lead">{t('songs.take.noWorlds')}</p>
		{/if}
	{:else}
		<div class="here">
			<button type="button" class="ui-btn square" aria-label={t('recipes.otherWorld')} use:tip={{ text: t('recipes.otherWorld'), side: 'top' }} onclick={leave}><ArrowLeft size={17} /></button>
			<span class="world__text"><b>{home.world.folder}</b><span>{home.build}</span></span>
		</div>
		{#if ready}
			{#if open}
				<div class="warn"><TriangleAlert size={18} /><span>{t('recipes.worldOpen')}</span><button type="button" class="ui-btn" onclick={() => void look()}><RefreshCw size={15} />{t('recipes.check')}</button></div>
			{/if}
			{#if done}
				<p class="good" role="status"><Check size={18} strokeWidth={3} />{t(done === 'put' ? 'songs.take.done' : 'songs.take.gone')}</p>
			{:else}
				<ul class="facts">
					<li>{t('recipes.fact.copy')}</li>
					<li>{t('songs.take.safe')}</li>
				</ul>
			{/if}
			{#if done === 'put'}
				{@render call()}
			{:else}
				<div class="foot"><button type="button" class="ui-btn ui-btn--accent big" disabled={busy || open} onclick={() => void put()}>{t(mine ? 'bosses.putAgain' : 'songs.take.put')}</button></div>
			{/if}
			{#if inside.length}
				<h3>{t('songs.take.inside')}</h3>
				<ul class="inside">
					{#each inside as one (one.id)}
						<li>
							<Music size={17} />
							<span>{one.name}</span>
							<button type="button" class="ui-icon-btn" disabled={busy || open} aria-label={t('recipes.takeOut')} use:tip={{ text: t('recipes.takeOut'), side: 'left' }} onclick={() => void write(inside.filter((s) => s.id !== one.id), 'gone')}><Trash2 size={16} /></button>
						</li>
					{/each}
				</ul>
			{/if}
		{/if}
	{/if}
</Modal>

<style>
	.ways,
	.pick {
		margin-bottom: 16px;
	}

	.lead,
	.note,
	.path {
		margin: 0 0 12px;
		color: var(--ui-text-soft);
		font-size: 14px;
		line-height: 1.5;
	}

	.note {
		margin: 14px 0 0;
		font-size: 13px;
	}

	.path {
		margin: 0;
		font-size: 13px;
		overflow-wrap: anywhere;
	}

	ol,
	.facts {
		display: grid;
		gap: 9px;
		margin: 0;
		padding-left: 22px;
		color: var(--ui-text);
		font-size: 14px;
		line-height: 1.5;
	}

	.worlds,
	.inside {
		display: grid;
		gap: 7px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.world,
	.inside li {
		display: flex;
		align-items: center;
		gap: 12px;
		box-sizing: border-box;
		width: 100%;
		padding: 9px 13px 9px 9px;
		border: 0;
		border-radius: 13px;
		background: var(--ui-field);
		color: var(--ui-text);
		font: inherit;
		text-align: left;
	}

	.world {
		cursor: pointer;
	}

	.world:hover {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	.world img,
	.world__blank {
		width: 44px;
		height: 44px;
		flex-shrink: 0;
		border-radius: 8px;
		image-rendering: pixelated;
	}

	.world__blank {
		display: flex;
		align-items: center;
		justify-content: center;
		background: var(--ui-chip);
	}

	.world__text {
		display: grid;
		flex: 1;
		gap: 2px;
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.world__text b {
		color: var(--ui-text-strong);
		font-size: 15px;
	}

	.world__text span {
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.here {
		display: flex;
		align-items: center;
		gap: 12px;
		margin-bottom: 14px;
	}

	.square {
		width: 38px;
		height: 38px;
		flex-shrink: 0;
		padding: 0;
	}

	.big {
		height: 40px;
		flex-shrink: 0;
		padding: 0 18px;
	}

	.foot {
		display: flex;
		align-items: center;
		gap: 14px;
		margin-top: 17px;
	}

	.warn,
	.good {
		display: flex;
		align-items: center;
		gap: 11px;
		margin: 0 0 13px;
		padding: 12px 15px;
		border-radius: 13px;
		background: #f7d25a;
		color: #1a0b13;
		font-size: 14px;
		font-weight: 600;
		line-height: 1.5;
	}

	.good {
		background: #73b454;
	}

	.warn span {
		flex: 1;
	}

	.warn button,
	.warn :global(svg),
	.good :global(svg) {
		flex-shrink: 0;
	}

	h3 {
		margin: 22px 0 10px;
		color: var(--ui-text-strong);
		font: 800 15px/1.3 var(--ui-head);
	}

	.inside li {
		padding: 6px 9px 6px 14px;
		font-size: 14px;
		font-weight: 600;
	}

	.inside li span {
		flex: 1;
		overflow-wrap: anywhere;
	}

	.line {
		margin-top: 10px;
	}
</style>
