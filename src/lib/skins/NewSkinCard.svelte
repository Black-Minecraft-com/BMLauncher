<script lang="ts">
	import { onMount } from 'svelte';
	import { fade } from 'svelte/transition';
	import { ImageUp, Paintbrush } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { DEFAULT_SKINS, defaultChoice, type SkinChoice } from './api.ts';
	import { drawing } from './draw/drawing.svelte.ts';
	import { toPng } from './draw/image.ts';
	import { blankSkin } from './draw/prepare.ts';
	import { snapshot } from './preview.ts';

	type Side = 'draw' | 'own';

	let { mine, busy = false, onbrowse, onfiles }: { mine: readonly SkinChoice[]; busy?: boolean; onbrowse: () => void; onfiles: (files: FileList | null) => void } = $props();

	const SHOWN_MOST = 8;
	const TURN_MS = 3200;

	let host: HTMLDivElement;
	let side = $state<Side | null>(null);
	let dragOver = $state(false);
	let turn = $state(0);
	let watched = $state(false);
	let pair = $state.raw<{ doll: string; skin: string } | null>(null);

	const shown = $derived([...mine, ...DEFAULT_SKINS.map((s) => defaultChoice(s))].slice(0, SHOWN_MOST));
	const lean = $derived(dragOver ? 'own' : side);

	$effect(() => {
		const { url, variant } = shown[turn % shown.length];
		let alive = true;
		Promise.all([snapshot(toPng(blankSkin(variant)), variant), snapshot(url, variant)])
			.then(([doll, skin]) => {
				if (alive) pair = { doll, skin };
			})
			.catch(() => undefined);
		return () => (alive = false);
	});

	$effect(() => {
		if (!watched || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
		const timer = setInterval(() => {
			if (!document.hidden) turn += 1;
		}, TURN_MS);
		return () => clearInterval(timer);
	});

	onMount(() => {
		const eye = new IntersectionObserver((seen) => (watched = seen[seen.length - 1].isIntersecting));
		eye.observe(host);
		return () => eye.disconnect();
	});

	function follow(e: PointerEvent) {
		if (e.pointerType === 'touch') return;
		const box = host.getBoundingClientRect();
		const x = (e.clientX - box.left) / box.width;
		const y = (e.clientY - box.top) / box.height;
		side = x < 0.64 - y * 0.28 ? 'draw' : 'own';
	}

	function drop(e: DragEvent) {
		e.preventDefault();
		dragOver = false;
		onfiles(e.dataTransfer?.files ?? null);
	}

	function dragLeft(e: DragEvent) {
		if (!(e.relatedTarget instanceof Node) || !host.contains(e.relatedTarget)) dragOver = false;
	}
</script>

<div
	class="two"
	class:two--draw={lean === 'draw'}
	class:two--own={lean === 'own'}
	class:two--drag={dragOver}
	class:two--busy={busy}
	role="group"
	aria-label={t('skins.add')}
	bind:this={host}
	onpointermove={follow}
	onpointerleave={() => (side = null)}
	ondragenter={(e) => {
		e.preventDefault();
		dragOver = true;
	}}
	ondragover={(e) => e.preventDefault()}
	ondragleave={dragLeft}
	ondrop={drop}
>
	<button type="button" class="half half--draw" use:tip={{ text: t('draw.openHint'), side: 'top' }} onclick={() => drawing.begin()} onfocus={() => (side = 'draw')} onblur={() => (side = null)}>
		{#if pair}<img src={pair.doll} alt="" draggable="false" />{/if}
		<span class="half__name"><Paintbrush size={20} />{t('draw.open')}</span>
	</button>
	<button type="button" class="half half--own" disabled={busy} use:tip={{ text: t('skins.addHint'), side: 'top' }} onclick={onbrowse} onfocus={() => (side = 'own')} onblur={() => (side = null)}>
		{#if pair}
			{#key pair.skin}<img src={pair.skin} alt="" draggable="false" transition:fade={{ duration: 420 }} />{/key}
		{/if}
		<span class="half__name"><ImageUp size={20} />{t('pseudo.upload')}</span>
	</button>
	<span class="seam" aria-hidden="true"></span>
</div>

<style>
	@property --cut {
		syntax: '<percentage>';
		inherits: true;
		initial-value: 50%;
	}

	.two {
		--cut: 50%;
		position: relative;
		overflow: hidden;
		container-type: inline-size;
		min-height: 210px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		transition:
			--cut 0.45s cubic-bezier(0.25, 1.25, 0.4, 1),
			transform 0.25s cubic-bezier(0.2, 0.8, 0.2, 1);
	}

	.two::after {
		content: '';
		position: absolute;
		inset: 0;
		border-radius: inherit;
		box-shadow: var(--ui-glass);
		pointer-events: none;
	}

	.two:hover,
	.two--drag {
		transform: translateY(-2px);
	}

	.two--draw {
		--cut: 76%;
	}

	.two--own {
		--cut: 24%;
	}

	.two--drag {
		--cut: -14%;
	}

	.two--busy {
		opacity: 0.6;
	}

	.half {
		position: absolute;
		inset: 0;
		padding: 0;
		border: 0;
		outline: none;
		color: var(--ui-text-strong);
		font: inherit;
		cursor: pointer;
	}

	.half--draw {
		clip-path: polygon(0 0, calc(var(--cut) + 14%) 0, calc(var(--cut) - 14%) 100%, 0 100%);
		background: var(--ui-surface);
	}

	.half--own {
		clip-path: polygon(calc(var(--cut) + 14%) 0, 100% 0, 100% 100%, calc(var(--cut) - 14%) 100%);
		background: color-mix(in srgb, var(--ui-accent) 16%, var(--ui-surface));
	}

	.half img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: contain;
		pointer-events: none;
	}

	.half__name {
		position: absolute;
		display: flex;
		flex-direction: column;
		gap: 4px;
		font-size: clamp(9.5px, 8.3cqi, 12.5px);
		font-weight: 700;
		line-height: 1.15;
		transition: opacity 0.18s ease;
	}

	.half__name :global(svg) {
		flex-shrink: 0;
		color: var(--ui-accent);
	}

	.half--draw .half__name {
		top: clamp(7px, 6cqi, 11px);
		left: clamp(6px, 6cqi, 11px);
		align-items: flex-start;
	}

	.half--own .half__name {
		right: clamp(6px, 6cqi, 11px);
		bottom: clamp(7px, 6cqi, 11px);
		align-items: flex-end;
	}

	.two--draw .half--own .half__name,
	.two--own .half--draw .half__name {
		opacity: 0;
	}

	.seam {
		position: absolute;
		inset: 0;
		clip-path: polygon(calc(var(--cut) + 14% - 1.5px) 0, calc(var(--cut) + 14% + 1.5px) 0, calc(var(--cut) - 14% + 1.5px) 100%, calc(var(--cut) - 14% - 1.5px) 100%);
		background: var(--ui-accent);
		pointer-events: none;
	}

	.two:has(:focus-visible) {
		outline: 2px solid var(--ui-accent);
		outline-offset: 2px;
	}

	@media (prefers-reduced-motion: reduce) {
		.two {
			transition: none;
		}
	}
</style>
