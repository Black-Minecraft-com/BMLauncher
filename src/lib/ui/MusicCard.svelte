<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { ListMusic, SkipForward } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { mine } from '#lib/music/mine.svelte.ts';
	import { music } from '#lib/music/music.svelte.ts';
	import Segments from './Segments.svelte';
	import Slider from './Slider.svelte';
	import Switch from './Switch.svelte';

	let { anchor, onenter, onleave, onmine }: { anchor: HTMLElement; onenter: () => void; onleave: () => void; onmine: () => void } = $props();

	const GAP = 10;
	const NEAR = 4;
	let card: HTMLDivElement;
	let height = $state(0);
	let left = $state(0);
	let bottom = $state(0);

	const playing = $derived(music.now && (music.now.tune ? t(`music.tune.${music.now.tune}`) : music.now.title));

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

<svelte:window onresize={place} onpointerup={released} />

<div
	class="card"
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
		{#if mine.pieces.length}
			<Segments
				items={[{ id: 'ours', label: t('songs.ours') }, { id: 'mine', label: t('songs.mine') }]}
				value={music.own ? 'mine' : 'ours'}
				label={t('songs.which')}
				onpick={(id) => music.choose(id === 'mine')}
			/>
		{/if}
		{#if music.playing && playing}<div class="now">{t('settings.music.now', { name: playing })}</div>{/if}
		{#if !music.trying}<button type="button" class="ui-btn" onclick={() => music.skip()}><SkipForward size={15} /> {t('settings.music.next')}</button>{/if}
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
		width: 248px;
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

	.now {
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 12px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
