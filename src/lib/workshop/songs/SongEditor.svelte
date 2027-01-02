<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { ArrowLeft, Dices, Eraser, Gamepad2, Pause, Play, Save } from '@lucide/svelte';
	import { page } from '$app/state';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { mine } from '#lib/music/mine.svelte.ts';
	import { music } from '#lib/music/music.svelte.ts';
	import { DRUM_SOUNDS, MELODIC } from '#lib/music/noteBlocks.ts';
	import { bpmOf, clicksOf, crowded, DRUMS, emptySong, FASTEST, isEasy, isSilent, LONGEST_NAME, readSong, SLOWEST, songScore, surprise, WIDE, withMood, type Drum, type Song } from '#lib/music/songs.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import { wardrobe } from '#lib/skins/cosmetics/wardrobe.svelte.ts';
	import { currentSkin } from '#lib/skins/current.svelte.ts';
	import SkinStage from '#lib/skins/SkinStage.svelte';
	import Pixel from '#lib/ui/about/Pixel.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import Slider from '#lib/ui/Slider.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import SongTake from './SongTake.svelte';
	import { tileOf } from './tiles.ts';

	const DRAFT = 'song-draft';
	const COLUMNS = Array.from({ length: WIDE }, (_, i) => i);

	function first(): Song {
		const asked = mine.songs.find((s) => s.id === page.url.searchParams.get('id'));
		if (asked) return readSong(JSON.parse(JSON.stringify(asked))) ?? emptySong();
		try {
			return readSong(JSON.parse(localStorage.getItem(DRAFT) ?? 'null')) ?? emptySong();
		} catch {
			return emptySong();
		}
	}

	let song = $state(first());
	let sound = $state(0);
	let brush: number | null = null;
	let head = $state(-1);
	let said = $state('');
	let taken = $state.raw<Song | null>(null);
	const silent = $derived(isSilent(song));
	const rows = $derived(clicksOf(song));
	const speech = $derived(said || t(music.quiet ? 'songs.say.busy' : silent ? 'songs.say.empty' : music.trying ? 'songs.say.dance' : 'songs.say.ready'));

	$effect(() => {
		const text = JSON.stringify(song);
		try {
			localStorage.setItem(DRAFT, text);
		} catch {
			void 0;
		}
	});

	function listen(on: boolean) {
		said = '';
		music.try(on ? songScore(song) : null);
	}

	function change(next: Song) {
		song = next;
		if (music.trying) music.try(songScore(song));
	}

	const valueAt = (kind: number | Drum, at: number) => (typeof kind === 'number' ? song.lead[kind][at] : Number(song.drums[kind][at]));
	const paintOf = (kind: number | Drum) => (typeof kind === 'number' ? sound + 1 : 1);

	function put(kind: number | Drum, at: number, value: number) {
		const now = valueAt(kind, at);
		if (now === value) return;
		if (typeof kind !== 'number') song.drums[kind][at] = value > 0;
		else {
			if (value && !now && crowded(song, at)) return void (said = t('songs.say.crowd'));
			song.lead[kind][at] = value;
		}
		said = '';
		if (value && !music.trying) music.tap(song, kind, sound);
	}

	function press(e: PointerEvent, kind: number | Drum, at: number) {
		if (e.button !== 0) return;
		(e.currentTarget as HTMLElement).releasePointerCapture?.(e.pointerId);
		brush = valueAt(kind, at) === paintOf(kind) ? 0 : paintOf(kind);
		put(kind, at, brush);
	}

	function pick(next: number) {
		sound = next;
		said = '';
		if (!music.trying) music.tap(song, 12, next);
	}

	function rowsMode(all: boolean) {
		if (!all && !isEasy(song)) return void (said = t('songs.say.keepAll'));
		song.all = all;
	}

	function make() {
		song = surprise($state.snapshot(song));
		listen(true);
	}

	function wipe() {
		music.try(null);
		song = { ...emptySong(), id: song.id, name: song.name, pace: song.pace, sad: song.sad, all: song.all, band: song.band };
	}

	function save(): Song | null {
		const named = { ...$state.snapshot(song), name: song.name.trim() || t('songs.unnamed', { n: mine.songs.length + 1 }) };
		const done = mine.keep(named);
		said = t(done ? 'songs.say.kept' : 'songs.say.full', { name: named.name });
		if (done) {
			song.id = done.id;
			song.name = done.name;
		}
		return done;
	}

	function take() {
		const done = save();
		if (!done) return;
		music.try(null);
		taken = done;
	}

	onMount(() => {
		void music.learn();
		let frame = requestAnimationFrame(function follow() {
			frame = requestAnimationFrame(follow);
			const step = music.step();
			const next = step === null ? -1 : Math.floor(step / 2) % WIDE;
			if (next !== head) head = next;
		});
		return () => {
			cancelAnimationFrame(frame);
			music.try(null);
		};
	});
</script>

<svelte:window onpointerup={() => (brush = null)} onblur={() => (brush = null)} />

{#snippet line(kind: number | Drum, name: string)}
	{#if typeof kind === 'number'}<span class="clicks" aria-hidden="true">{kind}</span>
	{:else}<span class="clicks" role="img" aria-label={name} style:background-image={tileOf(DRUM_SOUNDS[kind].block)} use:tip={{ text: name, side: 'right' }}></span>{/if}
	{#each COLUMNS as at (at)}
		{@const value = valueAt(kind, at)}
		<button
			type="button"
			class="cell"
			class:on={value}
			class:strong={at % 8 === 0}
			class:hit={value && head === at}
			style:background-image={value ? tileOf(typeof kind === 'number' ? MELODIC[value - 1].block : DRUM_SOUNDS[kind].block) : undefined}
			aria-pressed={!!value}
			aria-label={t('songs.cell', { name, n: at + 1 })}
			onpointerdown={(e) => press(e, kind, at)}
			onpointerenter={() => brush !== null && put(kind, at, brush && paintOf(kind))}
			onkeydown={(e) => {
				if (e.key !== 'Enter' && e.key !== ' ') return;
				e.preventDefault();
				put(kind, at, value === paintOf(kind) ? 0 : paintOf(kind));
			}}
		></button>
	{/each}
{/snippet}

<div class="editor">
	<header class="top">
		<button type="button" class="ui-btn square" data-pad-back aria-label={t('banners.back')} use:tip={{ text: t('banners.back'), side: 'bottom' }} onclick={() => void navigateApp('/workshop')}><ArrowLeft size={18} /></button>
		<h1>{t('workshop.songs.title')}</h1>
		<input class="name" maxlength={LONGEST_NAME} placeholder={t('songs.name')} aria-label={t('songs.name')} bind:value={song.name} />
		<span class="gap"></span>
		<button type="button" class="ui-btn big" onclick={make}><Dices size={17} />{t('songs.surprise')}</button>
		<button type="button" class="ui-btn big" disabled={silent} onclick={save}><Save size={17} />{t('songs.save')}</button>
		<button type="button" class="ui-btn ui-btn--accent big" disabled={silent} onclick={take}><Gamepad2 size={17} />{t('banners.take')}</button>
	</header>

	<div class="main">
		<div class="sheet">
			<div class="blocks" role="group" aria-label={t('songs.sound')}>
				{#each MELODIC as one, i (one.id)}
					<button
						type="button"
						class="block"
						class:block--on={sound === i}
						aria-pressed={sound === i}
						aria-label={`${t(`songs.sound.${one.id}`)}, ${t(`songs.block.${one.block}`)}`}
						use:tip={{ text: `${t(`songs.sound.${one.id}`)}: ${t(`songs.block.${one.block}`)}`, side: 'bottom' }}
						style:background-image={tileOf(one.block)}
						onclick={() => pick(i)}
					></button>
				{/each}
				<b>{t(`songs.sound.${MELODIC[sound].id}`)}</b>
			</div>
			<div class="grid" style:--wide={WIDE} style:--rows={rows.length}>
				{#if head >= 0}<span class="head" style:grid-column="{head + 2} / {head + 3}" aria-hidden="true"></span>{/if}
				{#each rows as click (click)}{@render line(click, t('songs.row', { n: click }))}{/each}
				<span class="split"></span>
				{#each DRUMS as drum (drum)}{@render line(drum, t(`songs.drum.${drum}`))}{/each}
			</div>
			<div class="foot">
				<Pixel size={52} pet />
				{#key speech}<p aria-live="polite" in:fly={{ y: 6, duration: 160 }}>{speech}</p>{/key}
			</div>
		</div>

		<div class="side">
			<div class="stage">
				{#if currentSkin.url}<SkinStage skin={currentSkin.url} variant={currentSkin.variant} cape={wardrobe.drape ?? currentSkin.cape} outfit={wardrobe.visible} calm snug />{/if}
			</div>
			<section class="panel">
				<div class="play">
					<button type="button" class="ui-btn ui-btn--accent big wide" disabled={(silent && !music.trying) || music.quiet} onclick={() => listen(!music.trying)}>
						{#if music.trying}<Pause size={17} />{t('songs.stop')}{:else}<Play size={17} />{t('songs.start')}{/if}
					</button>
					<button type="button" class="ui-btn square" disabled={silent} aria-label={t('songs.wipe')} use:tip={{ text: t('songs.wipe'), side: 'left' }} onclick={wipe}><Eraser size={17} /></button>
				</div>
				<div class="line"><span>{t('songs.speed')}</span><b>{bpmOf(song)}</b></div>
				<Slider value={SLOWEST - song.pace} min={0} max={SLOWEST - FASTEST} step={1} label={t('songs.speed')} valueText={String(bpmOf(song))} tone="var(--ui-accent)" slim oninput={(n) => (song.pace = SLOWEST - n)} onchange={(n) => change({ ...$state.snapshot(song), pace: SLOWEST - n })} />
				<Segments items={[{ id: 'happy', label: t('songs.happy') }, { id: 'sad', label: t('songs.sad') }]} value={song.sad ? 'sad' : 'happy'} label={t('songs.mood')} onpick={(id) => change(withMood($state.snapshot(song), id === 'sad'))} />
				<Switch checked={song.all} onchange={rowsMode}>{t('songs.all')}</Switch>
				<Switch checked={song.band} onchange={(band) => (song.band = band)}>{t('songs.band')}</Switch>
			</section>
		</div>
	</div>
</div>

{#if taken}<SongTake song={taken} onclose={() => (taken = null)} />{/if}

<style>
	.editor {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		min-width: 0;
		min-height: 0;
		user-select: none;
	}

	.top {
		display: flex;
		align-items: center;
		gap: 11px;
		padding: 2px 4px 0 2px;
	}

	h1 {
		margin: 0;
		color: var(--ui-text-strong);
		font: 800 20px/1.3 var(--ui-head);
		white-space: nowrap;
	}

	.name {
		width: 210px;
		min-width: 90px;
		height: 38px;
		box-sizing: border-box;
		padding: 0 13px;
		border: 0;
		border-radius: 11px;
		background: var(--ui-field);
		color: var(--ui-text-strong);
		font: inherit;
		font-size: 14px;
	}

	.square {
		width: 38px;
		height: 38px;
		flex-shrink: 0;
		padding: 0;
	}

	.big {
		height: 38px;
		flex-shrink: 0;
		padding: 0 16px;
	}

	.gap {
		flex: 1;
	}

	.main {
		display: grid;
		flex: 1;
		grid-template-columns: minmax(0, 1fr) 270px;
		grid-template-rows: minmax(0, 1fr);
		gap: 13px;
		min-height: 0;
	}

	.sheet {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		padding: 16px 16px 10px;
		border-radius: 18px;
		background: #3a4152;
	}

	.grid {
		position: relative;
		display: grid;
		flex: 1;
		grid-template-columns: 24px repeat(var(--wide), minmax(0, 1fr));
		grid-template-rows: repeat(var(--rows), minmax(0, 1fr)) 8px repeat(3, minmax(0, 1fr));
		gap: 2px;
		min-height: 0;
		touch-action: none;
	}

	.head {
		position: absolute;
		inset: -5px -1px;
		border-radius: 6px;
		background: rgb(255 255 255 / 0.16);
		pointer-events: none;
	}

	.split {
		grid-column: 1 / -1;
	}

	.cell {
		min-width: 0;
		min-height: 0;
		padding: 0;
		border: 0;
		border-radius: 4px;
		background: rgb(14 16 24 / 0.42);
		cursor: pointer;
	}

	.cell.strong {
		background: rgb(14 16 24 / 0.62);
	}

	.cell:not(.on):hover {
		background: rgb(255 255 255 / 0.2);
	}

	.cell:focus-visible {
		outline: 2px solid #ffffff;
	}

	.cell.on {
		background-position: center;
		background-repeat: no-repeat;
		background-size: 100% auto;
		image-rendering: pixelated;
	}

	.cell.hit {
		filter: brightness(1.45);
		outline: 2px solid #ffffff;
		outline-offset: -1px;
	}

	.clicks {
		display: flex;
		align-items: center;
		justify-content: center;
		min-height: 0;
		border-radius: 4px;
		background-position: center;
		background-repeat: no-repeat;
		background-size: 18px 18px;
		color: rgb(255 255 255 / 0.55);
		font-size: 11px;
		font-weight: 700;
		line-height: 1;
	}

	.blocks {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.blocks b {
		margin-left: 6px;
		overflow: hidden;
		color: #ffffff;
		font-size: 14px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.block {
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		padding: 0;
		border: 0;
		border-radius: 7px;
		background-size: 100% 100%;
		cursor: pointer;
		image-rendering: pixelated;
	}

	.block:hover {
		outline: 2px solid rgb(255 255 255 / 0.55);
	}

	.block--on,
	.block--on:hover,
	.block:focus-visible {
		outline: 3px solid #ffffff;
	}

	.foot {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	p {
		margin: 0;
		padding: 9px 13px;
		border-radius: 12px;
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-size: 13px;
		font-weight: 700;
		line-height: 1.35;
	}

	.side {
		display: flex;
		flex-direction: column;
		gap: 13px;
		min-height: 0;
	}

	.stage {
		position: relative;
		flex: 1;
		overflow: hidden;
		min-height: 0;
		border-radius: 18px;
		background: #3a4152;
	}

	.panel {
		display: flex;
		flex-direction: column;
		flex-shrink: 0;
		gap: 12px;
		box-sizing: border-box;
		max-height: 70%;
		overflow: hidden auto;
		padding: 14px 12px;
		border-radius: 18px;
		background: var(--ui-surface);
	}

	.play {
		display: flex;
		gap: 8px;
		padding: 2px 4px 4px 2px;
	}

	.wide {
		flex: 1;
	}

	.line {
		display: flex;
		justify-content: space-between;
		color: var(--ui-text-soft);
		font-size: 14px;
	}

	.line b {
		color: var(--ui-text-strong);
	}
</style>
