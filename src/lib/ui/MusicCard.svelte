<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { Heart, ListMusic, Repeat, SkipBack, SkipForward, WandSparkles } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { MOST_FAVOURITES } from '#lib/music/favourites.ts';
	import { FASTEST, SLOWEST, USUAL } from '#lib/music/speed.ts';
	import { mine } from '#lib/music/mine.svelte.ts';
	import { music, type Shelf } from '#lib/music/music.svelte.ts';
	import Segments from './Segments.svelte';
	import Slider from './Slider.svelte';
	import Switch from './Switch.svelte';
	import { tip } from './tooltip.ts';

	let { anchor, onenter, onleave, onmine, onclose }: { anchor: HTMLElement; onenter: () => void; onleave: () => void; onmine: () => void; onclose: () => void } = $props();

	const GAP = 10;
	const NEAR = 4;
	let card: HTMLDivElement;
	let height = $state(0);
	let left = $state(0);
	let bottom = $state(0);

	const tune = $derived(music.now?.made);
	const liked = $derived(tune ? mine.liked(tune) : null);
	const playing = $derived(liked?.no ? t('music.live.name', { no: liked.no }) : music.now && (music.now.tune ? t(`music.tune.${music.now.tune}`) : music.now.title));
	let full = $state(false);

	function like() {
		if (!tune) return;
		full = false;
		if (liked) mine.unlike(tune);
		else full = !mine.like(tune);
	}

	const shelves = $derived<Shelf[]>(['ours', ...(mine.own.length ? ['mine' as const] : []), ...(mine.favourites.length ? ['liked' as const] : [])]);
	const live = $derived(music.source === 'live');

	function place() {
		const r = anchor.getBoundingClientRect();
		left = r.right + NEAR;
		bottom = Math.max(GAP, Math.min(innerHeight - r.bottom, innerHeight - height - GAP));
	}

	$effect(() => {
		void height;
		place();
	});

	function released(e: PointerEvent) {
		const at = e.target as Node;
		if (!card.contains(at) && !anchor.contains(at)) onleave();
	}

	onMount(() => {
		place();
		void mine.load();
	});
</script>

<svelte:window onresize={place} onpointerup={released} onkeydown={e => {
	if (e.key !== 'Escape' || e.defaultPrevented || !card.contains(document.activeElement)) return;
	e.preventDefault();
	onclose();
}} />

<div
	class="card"
	data-music-panel
	role="group"
	aria-label={t('settings.music.title')}
	style:left="{left}px"
	style:bottom="{bottom}px"
	bind:this={card}
	bind:clientHeight={height}
	onpointerenter={onenter}
	onpointerleave={(e) => !e.buttons && onleave()}
	transition:fly={{ x: -8, duration: 160 }}
>
	<Switch checked={music.on} onchange={(v) => music.set(v)}>{t('settings.music.title')}</Switch>
	{#if music.on}
		<div class="line"><span>{t('settings.music.volume')}</span><b>{music.volume}%</b></div>
		<Slider
			slim
			value={music.volume}
			min={5}
			max={100}
			step={5}
			label={t('settings.music.volume')}
			valueText={`${music.volume}%`}
			tone="var(--ui-accent)"
			oninput={(v) => (music.volume = v)}
			onchange={(v) => music.setVolume(v)}
		/>
		{#if !music.trying}
			<div class="line"><span>{t('music.speed')}</span><b>{music.speed}%</b></div>
			<Slider
				slim
				value={music.speed}
				min={SLOWEST}
				max={FASTEST}
				step={5}
				label={t('music.speed')}
				valueText={`${music.speed}%`}
				tone="var(--ui-accent)"
				ticks={[{ at: USUAL }]}
				oninput={(v) => (music.speed = v)}
				onchange={(v) => music.setSpeed(v)}
			/>
		{/if}
		{#if shelves.length > 1}
			<div class="shelves">
				<Segments items={shelves.map((id) => ({ id, label: t(`songs.${id}`) }))} value={music.shelf} label={t('songs.which')} onpick={(id) => music.choose(id)} />
			</div>
		{/if}
		{#if music.playing && playing}<div class="now">{t('settings.music.now', { name: playing })}</div>{/if}
		{#if !music.trying}
			<div class="keys">
				{#if live}<button type="button" class="ui-btn" disabled={!music.earlier} aria-label={t('music.live.prev')} use:tip={t('music.live.prev')} onclick={() => music.back()}><SkipBack size={15} /></button>{/if}
				<button type="button" class="ui-btn" class:ui-btn--accent={music.loop} aria-pressed={music.loop} aria-label={t('music.loop')} use:tip={t('music.loop')} onclick={() => music.setLoop(!music.loop)}><Repeat size={15} /></button>
				{#if tune}<button type="button" class="ui-btn" class:ui-btn--accent={liked} aria-pressed={!!liked} aria-label={t('music.live.like')} use:tip={t(liked ? 'music.live.unlike' : 'music.live.like')} onclick={like}><Heart size={15} fill={liked ? 'currentColor' : 'none'} /></button>{/if}
			</div>
		{/if}
		{#if full}<div class="hint">{t('music.live.full', { most: MOST_FAVOURITES })}</div>{/if}
		{#if live && !music.trying}<div class="hint">{t('music.live.hint')}</div>{/if}
		{#if !music.trying}
			<button type="button" class="ui-btn" class:ui-btn--accent={live} onclick={() => music.invent()}><WandSparkles size={15} /> {t(live ? 'music.live.again' : 'music.live.make')}</button>
			<button type="button" class="ui-btn" onclick={() => music.next()}><SkipForward size={15} /> {t(live ? 'music.live.back' : 'settings.music.next')}</button>
		{/if}
	{/if}
	<button type="button" class="ui-btn" onclick={onmine}><ListMusic size={15} /> {t('songs.title')}</button>
</div>

<style>
	.card {
		position: fixed;
		z-index: 60;
		display: flex;
		flex-direction: column;
		gap: 10px;
		width: 272px;
		padding: 14px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-pop-shadow);
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.line {
		display: flex;
		justify-content: space-between;
	}

	.line b {
		color: var(--ui-text-strong);
	}

	.shelves :global(.segments) {
		display: flex;
		flex-wrap: wrap;
	}

	.shelves :global(.segment) {
		flex: 1 1 auto;
		justify-content: center;
		padding: 6px 8px;
	}

	.keys {
		display: flex;
		gap: 8px;
	}

	.keys button {
		flex: 1;
	}

	.hint {
		font-size: 12px;
		line-height: 1.4;
	}

	.now {
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
