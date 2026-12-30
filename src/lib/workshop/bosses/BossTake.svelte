<script lang="ts">
	import { onMount } from 'svelte';
	import { convertFileSrc } from '@tauri-apps/api/core';
	import { ArrowLeft, ArrowRight, Check, FileDown, Globe, RefreshCw, Trash2, TriangleAlert } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { relativeTime } from '#lib/ui/catalog/types.ts';
	import { displayName, errorText, splitVersionId } from '#lib/ui/home/describe.ts';
	import { library } from '#lib/ui/library.svelte.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import CopyLine from '../CopyLine.svelte';
	import { bossesApi, type Entry, type World } from './api.ts';
	import MobFace from './MobFace.svelte';
	import { pagesOf, slugsOf, summonOf, type Words } from './pack.ts';
	import { readEntries, type BossStudio } from './studio.svelte.ts';

	let { studio, onclose }: { studio: BossStudio; onclose: () => void } = $props();

	type Way = 'world' | 'file';
	type Home = { rowId: string; build: string; world: World };

	let way = $state<Way>('world');
	let homes = $state.raw<Home[] | null>(null);
	let home = $state.raw<Home | null>(null);
	let inside = $state.raw<Entry[]>([]);
	let open = $state(false);
	let ready = $state(false);
	let busy = $state(false);
	let done = $state<'put' | 'gone' | null>(null);
	let error = $state<string | null>(null);
	let file = $state<string | null>(null);

	const kit = $derived(studio.kit!);
	const slugs = $derived(slugsOf(inside));
	const mine = $derived(inside.find((e) => e.id === studio.savedId) ?? null);
	const offer = $derived(studio.altar?.name ?? '');
	const block = $derived(kit.altar?.name ?? '');
	const ways = $derived([
		{ id: 'world' as Way, label: t('recipes.way.world') },
		{ id: 'file' as Way, label: t('recipes.way.file') }
	]);
	const words: Words = {
		get about() {
			return t('bosses.packAbout');
		},
		get peaceful() {
			return t('bosses.fact.peaceful');
		},
		offer: (boss, thing, where) => `${boss}: ${t('bosses.callAltar', { block: where, offer: thing })}`
	};
	const pages = (entries: readonly Entry[]) => pagesOf(kit, studio.gear!, entries.map((e) => studio.ready(e)), words);

	onMount(async () => {
		const rows = library.rows.filter((row) => splitVersionId(row.sourceVersionId).game === kit.version);
		const found = await Promise.all(
			rows.map(async (row) => {
				const worlds = await bossesApi.worlds(row.rowId).catch(() => []);
				return worlds.map((world) => ({ rowId: row.rowId, build: displayName(row), world }));
			})
		);
		homes = found.flat().sort((a, b) => (b.world.modified ?? 0) - (a.world.modified ?? 0));
	});

	async function look() {
		if (!home) return;
		error = null;
		try {
			const now = await bossesApi.world(home.rowId, home.world.folder);
			inside = readEntries(now.book);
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

	async function write(entries: Entry[], how: 'put' | 'gone') {
		if (!home || busy) return;
		busy = true;
		error = null;
		done = null;
		try {
			await bossesApi.put(home.rowId, home.world.folder, pages(entries));
			await look();
			done = how;
		} catch (e) {
			error = errorText(e);
			await bossesApi.world(home.rowId, home.world.folder).then((now) => (open = now.open), () => undefined);
		} finally {
			busy = false;
		}
	}

	async function put() {
		const entry = await studio.save();
		if (!entry) {
			error = studio.error;
			return;
		}
		await write(inside.some((e) => e.id === entry.id) ? inside.map((e) => (e.id === entry.id ? entry : e)) : [...inside, entry], 'put');
	}

	async function toFile() {
		if (busy) return;
		busy = true;
		error = null;
		try {
			const entry = await studio.save();
			if (entry) file = await bossesApi.file(entry.name, pages([entry]));
			else error = studio.error;
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
</script>

{#snippet call(entry: Entry, among: Map<string, string>)}
	<h3>{t('bosses.call')}</h3>
	<ul class="facts">
		<li>{t('bosses.callAltar', { offer, block })}</li>
		<li>{t('bosses.callCommand')}</li>
	</ul>
	<div class="line"><CopyLine text={summonOf(among.get(entry.id) ?? '')} /></div>
	<p class="note">{t('bosses.callPlace')}</p>
{/snippet}

<Modal title={t('banners.take')} wide {onclose}>
	<div class="ways"><Segments items={ways} value={way} label={t('recipes.way')} onpick={(next) => (way = next)} /></div>

	{#if error}<div class="ui-error" role="alert">{error}</div>{/if}

	{#if way === 'file'}
		<ol>
			<li>{t('bosses.file.save')}</li>
			<li>{t('recipes.file.put')}</li>
			<li>{t('bosses.file.start')}</li>
		</ol>
		<div class="foot">
			<button type="button" class="ui-btn ui-btn--accent big" disabled={busy} onclick={() => void toFile()}><FileDown size={17} />{t('recipes.file.button')}</button>
			{#if file}<span class="path">{file}</span>{/if}
		</div>
		<p class="note">{t('bosses.onlyVersion', { version: kit.version })}</p>
		{#if file && studio.saved}{@render call(studio.saved, slugsOf([studio.saved]))}{/if}
	{:else if !home}
		{#if homes?.length}
			<p class="lead">{t('bosses.pickWorld', { version: kit.version })}</p>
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
			<p class="lead">{t('bosses.noWorlds', { version: kit.version })}</p>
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
				<p class="good" role="status"><Check size={18} strokeWidth={3} />{t(done === 'put' ? 'bosses.done.put' : 'bosses.done.gone')}</p>
			{:else}
				<ul class="facts">
					<li>{t('recipes.fact.copy')}</li>
					<li>{t('bosses.fact.peaceful')}</li>
					<li>{t('bosses.fact.blocks')}</li>
				</ul>
			{/if}
			{#if done === 'put' && mine}
				{@render call(mine, slugs)}
			{:else}
				<div class="foot"><button type="button" class="ui-btn ui-btn--accent big" disabled={busy || open} onclick={() => void put()}>{t(mine ? 'bosses.putAgain' : 'bosses.put')}</button></div>
			{/if}
			{#if inside.length}
				<h3>{t('bosses.inside')}</h3>
				<ul class="inside">
					{#each inside as entry (entry.id)}
						{@const mob = kit.mobs[entry.boss.mob]}
						<li>
							<span class="inside__icon">{#if mob}<MobFace id={entry.boss.mob} skin={mob.skin} size={30} />{:else}?{/if}</span>
							<span>{entry.name}</span>
							<button type="button" class="ui-icon-btn" disabled={busy || open} aria-label={t('recipes.takeOut')} use:tip={{ text: t('recipes.takeOut'), side: 'left' }} onclick={() => void write(inside.filter((e) => e.id !== entry.id), 'gone')}><Trash2 size={16} /></button>
						</li>
					{/each}
				</ul>
			{/if}
		{/if}
	{/if}
</Modal>

<style>
	.ways {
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
		padding: 6px 9px 6px 12px;
		font-size: 14px;
		font-weight: 600;
	}

	.inside li span:nth-child(2) {
		flex: 1;
		overflow-wrap: anywhere;
	}

	.line {
		margin-top: 12px;
	}

	.inside__icon {
		width: 32px;
		flex-shrink: 0;
	}
</style>
