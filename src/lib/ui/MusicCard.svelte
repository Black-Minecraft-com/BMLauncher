<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { SkipForward } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { music } from '#lib/music/music.svelte.ts';
	import Slider from './Slider.svelte';
	import Switch from './Switch.svelte';

	let { anchor, onenter, onleave }: { anchor: HTMLElement; onenter: () => void; onleave: () => void } = $props();

	const GAP = 10;
	let card: HTMLDivElement;
	let height = $state(0);
	let left = $state(0);
	let bottom = $state(0);

	function place() {
		const r = anchor.getBoundingClientRect();
		left = (anchor.closest('nav')?.getBoundingClientRect().right ?? r.right) + GAP;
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

	onMount(place);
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
		{#if music.playing && music.tune}<div class="now">{t('settings.music.now', { name: t(`music.tune.${music.tune}`) })}</div>{/if}
		<button type="button" class="ui-btn" onclick={() => music.skip()}><SkipForward size={15} /> {t('settings.music.next')}</button>
	{/if}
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
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
