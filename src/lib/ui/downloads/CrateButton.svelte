<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '../tooltip.ts';
	import CloseAsk from './CloseAsk.svelte';
	import JobDetails from './JobDetails.svelte';
	import CloseChoice from './CloseChoice.svelte';
	import Crate from './Crate.svelte';
	import CratePanel from './CratePanel.svelte';
	import CrateGreeting from './CrateGreeting.svelte';
	import { downloads } from './downloads.svelte.ts';
	import NickText from '../NickText.svelte';
	import { jobTitle, speedText } from './words.ts';

	let { narrow }: { narrow: boolean } = $props();

	const GAP = 12;
	const BESIDE = 8;
	const TOP = 60;
	const ROOMY = 440;
	let button = $state<HTMLButtonElement | null>(null);
	let panel = $state<HTMLElement | null>(null);
	let at = $state({ left: 0, bottom: 0 });

	const percent = $derived(downloads.fill === null ? '' : `${Math.floor(downloads.fill * 100)}%`);
	const short = $derived(downloads.busy === 'paused' ? t('crate.short.paused') : downloads.busy === 'offline' ? t('crate.short.offline') : percent);
	const count = $derived(downloads.running.length + downloads.queued.length);
	const lead = $derived(downloads.running[0] ?? downloads.queued[0] ?? null);
	const still = $derived(downloads.busy === 'paused' || downloads.busy === 'offline');
	const title = $derived(lead ? ((lead.kind === 'version' ? downloads.lookOf(lead.title)?.name : null) ?? jobTitle(lead)) : t('crate.nav'));
	const facts = $derived(
		(still ? [short, percent] : [percent, speedText(downloads.speed)]).filter(Boolean).join(' · ') || t(`crate.mood.${downloads.mood}`)
	);
	const side = $derived(still ? short : speedText(downloads.speed) || percent);
	const status = $derived([downloads.busy === 'paused' || downloads.busy === 'offline' ? short : t(`crate.mood.${downloads.mood}`), percent].filter(Boolean).join(', '));

	function place() {
		const r = button?.getBoundingClientRect();
		if (!r) return;
		const column = button?.closest('nav')?.getBoundingClientRect().right ?? r.right;
		at = { left: column + BESIDE, bottom: r.bottom - TOP < ROOMY ? GAP : Math.max(GAP, innerHeight - r.bottom) };
	}

	function outside(e: PointerEvent) {
		const to = e.target as Node;
		if (downloads.open && !panel?.contains(to) && !button?.contains(to)) downloads.show(false);
	}

	function key(e: KeyboardEvent) {
		if (e.key !== 'Escape' || !downloads.open) return;
		downloads.show(false);
		button?.focus();
	}

	$effect(() => {
		void narrow;
		if (!(downloads.open || downloads.greeting) || !button) return;
		place();
		const watch = new ResizeObserver(place);
		watch.observe(button);
		return () => watch.disconnect();
	});

	onMount(() => downloads.start());
</script>

<svelte:window onpointerdown={outside} onkeydown={key} onresize={place} />

<button
	bind:this={button}
	type="button"
	class="box"
	class:box--narrow={narrow}
	class:box--open={downloads.open}
	class:box--busy={count > 0}
	class:box--still={still}
	aria-expanded={downloads.open}
	aria-label={[t('crate.nav'), count ? title : '', status].filter(Boolean).join('. ')}
	use:tip={{ text: downloads.open ? '' : count ? `${title}: ${facts}` : narrow ? `${title} · ${status}` : '', side: 'right' }}
	onclick={() => downloads.show(!downloads.open)}
>
	{#key downloads.hops}
		<span class="box__art" class:box__art--hop={downloads.hops > 0}>
			<Crate mood={downloads.mood} fill={downloads.fill} mark={downloads.active ? null : downloads.mark} />
		</span>
	{/key}
	{#if count}
		<span class="box__track" class:box__track--blind={downloads.fill === null} style:--part={downloads.fill ?? 0}><i></i></span>
		<span class="box__title"><NickText text={title} /></span>
		<span class="box__side">{side}</span>
		{#if count > 1}<span class="box__count">{count}</span>{/if}
	{:else}
		<span class="box__label">{t('crate.nav')}</span>
	{/if}
</button>

{#if downloads.greeting && !downloads.open}
	<CrateGreeting left={at.left} bottom={at.bottom} />
{/if}
<CloseAsk />
{#if downloads.details}<JobDetails job={downloads.details} onclose={() => (downloads.details = null)} />{/if}
<CloseChoice />

{#if downloads.open}
	<div
		bind:this={panel}
		class="panel"
		role="dialog"
		aria-label={t('crate.title')}
		style:left="{at.left}px"
		style:bottom="{at.bottom}px"
		style:--left="{at.left}px"
		style:--bottom="{at.bottom}px"
		transition:fly={{ y: 8, duration: matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 150 }}
	>
		<CratePanel />
	</div>
{/if}

<style>
	.box {
		position: relative;
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		height: 38px;
		padding: 0 12px;
		border: 0;
		border-radius: 10px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 14px;
		font-weight: 500;
		text-align: left;
		cursor: pointer;
	}

	.box:hover,
	.box--open {
		background: var(--ui-surface);
		color: var(--ui-text-strong);
	}

	.box__art {
		display: flex;
		width: 19px;
	}

	.box__art--hop {
		animation: hop 0.42s cubic-bezier(0.3, 0, 0.4, 1) 1;
	}

	.box__label {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.box--busy {
		gap: 9px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.box__track {
		position: absolute;
		inset: 0;
		overflow: hidden;
		border-radius: inherit;
		pointer-events: none;
	}

	.box__track i {
		position: absolute;
		inset: 0 auto 0 0;
		width: calc(var(--part) * 100%);
		border-bottom: 3px solid var(--ui-accent);
		background: rgb(var(--ui-accent-rgb) / 0.16);
		transition: width 0.4s ease;
	}

	.box__track--blind i {
		width: 34%;
		animation: seek 1.7s ease-in-out infinite alternate;
	}

	.box--still .box__track i {
		border-color: var(--ui-text-muted);
		background: rgb(127 127 127 / 0.12);
		animation-play-state: paused;
	}

	.box__art,
	.box__title,
	.box__side {
		position: relative;
	}

	.box__title {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		color: var(--ui-text-strong);
		font-size: 12.5px;
		font-weight: 700;
		letter-spacing: -0.01em;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.box__side {
		flex-shrink: 0;
		color: var(--ui-text-soft);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.box__count {
		position: absolute;
		top: -5px;
		right: -2px;
		display: grid;
		place-items: center;
		min-width: 15px;
		height: 15px;
		padding: 0 3px;
		border-radius: 5px;
		background: var(--ui-accent);
		box-shadow: 0 0 0 2px var(--ui-ink);
		color: var(--ui-on-accent);
		font-size: 10px;
		font-weight: 800;
		font-variant-numeric: tabular-nums;
	}

	.box--narrow {
		justify-content: center;
		padding: 0;
	}

	.box--narrow .box__art {
		width: 20px;
	}

	.box--narrow .box__title,
	.box--narrow .box__side,
	.box--narrow .box__label {
		display: none;
	}

	.panel {
		position: fixed;
		z-index: 40;
		display: flex;
		flex-direction: column;
		width: min(390px, calc(100vw - var(--left) - 12px));
		max-height: min(580px, calc(100vh - var(--bottom) - 58px));
		overflow: hidden;
		border: 2px solid var(--ui-ink);
		border-radius: 16px;
		background: var(--ui-surface);
		box-shadow: var(--ui-pop-shadow);
		color: var(--ui-text);
	}

	@keyframes seek {
		from {
			left: 0;
		}
		to {
			left: 66%;
		}
	}

	@keyframes hop {
		45% {
			transform: translateY(-7px);
		}
		75% {
			transform: translateY(1px);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.box__art--hop,
		.box__track--blind i {
			animation: none;
		}
	}
</style>
