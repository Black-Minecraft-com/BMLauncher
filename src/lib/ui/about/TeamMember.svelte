<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { Orbit } from './orbit.svelte.ts';
	import Musya from './Musya.svelte';
	import { purr } from './purr.ts';
	import type { Spot } from './teamBoard.svelte.ts';
	import VideoCard from './VideoCard.svelte';

	let { s, orbit }: { s: Spot; orbit: Orbit } = $props();

	const word = (text: string) => (text.startsWith('about.') ? t(text) : text);
	const name = $derived(word(s.m.name));

	function tilt(e: PointerEvent) {
		const el = e.currentTarget as HTMLElement;
		const r = el.getBoundingClientRect();
		el.style.setProperty('--tx', String(((e.clientX - r.left) / r.width - 0.5) * 2));
		el.style.setProperty('--ty', String(((e.clientY - r.top) / r.height - 0.5) * 2));
	}

	function untilt(e: PointerEvent) {
		const el = e.currentTarget as HTMLElement;
		el.style.setProperty('--tx', '0');
		el.style.setProperty('--ty', '0');
	}

	const PURR_MS = 2600;
	let purring = $state(false);
	let calm: ReturnType<typeof setTimeout> | undefined;

	$effect(() => () => clearTimeout(calm));

	function stroke() {
		purr();
		purring = true;
		clearTimeout(calm);
		calm = setTimeout(() => (purring = false), PURR_MS);
	}

	function open() {
		if (!orbit.clickAllowed()) return;
		if (s.m.url) openExternal(s.m.url);
		else if (s.m.cat) stroke();
	}
</script>

<button
	type="button"
	class="member"
	class:member--busy={orbit.dragging}
	class:member--drag={orbit.dragging === s.m.id}
	style:left="{s.x}px"
	style:top="{s.y}px"
	use:tip={{ text: t(s.m.tip), side: 'bottom' }}
	onpointerdown={(e) => orbit.down(s.m.id, e)}
	onpointermove={(e) => {
		tilt(e);
		orbit.move(e);
	}}
	onpointerup={() => orbit.up()}
	onpointercancel={() => orbit.up()}
	onpointerleave={untilt}
	onclick={open}
>
	<span class="member__face">
		{#if s.m.gear}<span class="member__gear"><VideoCard /></span>{/if}
		{#if s.m.cat}<Musya {purring} />{:else if s.m.avatar && s.m.tile}<span class="member__tile" style:--tile={s.m.tile}><img src={s.m.avatar} alt="" width="62" height="62" draggable="false" /></span>{:else if s.m.avatar}<img src={s.m.avatar} alt="" width="62" height="62" draggable="false" />{:else if s.m.blank}<span class="member__blank"></span>{:else}<span class="member__letter" aria-hidden="true">{name.slice(0, 1)}</span>{/if}
	</span>
	<span class="member__name">{name}</span>
	{#if s.m.role}<span class="member__role">{word(s.m.role)}</span>{/if}
</button>

<style>
	.member__blank {
		width: 100%;
		height: 100%;
		border-radius: 50%;
		background: #000000;
	}

	.member {
		--tx: 0;
		--ty: 0;
		position: absolute;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 3px;
		width: 144px;
		padding: 0;
		border: 0;
		background: none;
		color: inherit;
		font: inherit;
		cursor: grab;
		touch-action: none;
		user-select: none;
		z-index: 2;
		transform: translate(-50%, -40px);
	}

	.member--busy {
		cursor: grabbing;
	}

	.member__face {
		display: grid;
		place-items: center;
		width: 80px;
		height: 80px;
		margin-bottom: 6px;
		border-radius: 50%;
		background: var(--ui-surface-hover);
		box-shadow:
			var(--ui-glass),
			0 0 0 2px rgb(var(--ui-accent-rgb) / 0.35),
			0 10px 30px -14px rgb(var(--ui-accent-rgb) / 0.6);
		transform: perspective(400px) rotateX(calc(var(--ty) * -14deg)) rotateY(calc(var(--tx) * 16deg));
		transition:
			transform 0.25s cubic-bezier(0.2, 0.7, 0.2, 1),
			box-shadow 0.2s ease;
	}

	.member:hover .member__face {
		box-shadow:
			var(--ui-glass),
			0 0 0 2.5px rgb(var(--ui-accent-rgb) / 0.8),
			0 14px 40px -12px rgb(var(--ui-accent-rgb) / 0.85);
	}

	.member--drag {
		z-index: 3;
	}

	.member--drag .member__face {
		transform: scale(1.1);
		box-shadow:
			var(--ui-glass),
			0 0 0 3px rgb(var(--ui-accent-rgb) / 0.9),
			0 22px 50px -12px rgb(var(--ui-accent-rgb) / 0.9);
	}

	.member__face img {
		width: 80px;
		height: 80px;
		border-radius: 50%;
		object-fit: cover;
		pointer-events: none;
	}

	.member__tile {
		display: grid;
		place-items: center;
		width: 80px;
		height: 80px;
		border-radius: 50%;
		background:
			radial-gradient(circle at 32% 26%, rgb(255 255 255 / 0.5), transparent 42%),
			radial-gradient(circle at 50% 62%, rgb(var(--tile) / 0.6), rgb(var(--tile) / 0.15) 78%);
	}

	.member__face .member__tile img {
		pointer-events: none;
		width: 66px;
		height: 66px;
		border-radius: 0;
		object-fit: contain;
		transform: translateY(-3px);
		filter: drop-shadow(0 6px 8px rgb(0 0 0 / 0.35));
		transition: transform 0.3s cubic-bezier(0.2, 0.7, 0.2, 1.4);
	}

	.member:hover .member__tile img,
	.member--drag .member__tile img {
		transform: translateY(-7px) scale(1.1) rotate(-6deg);
	}

	.member__gear {
		pointer-events: none;
		--spin: 0.5s;
		position: absolute;
		right: -20px;
		bottom: -5px;
		z-index: 1;
		width: 50px;
		transform: rotate(-7deg);
		transition: transform 0.3s cubic-bezier(0.2, 0.7, 0.2, 1.4);
	}

	.member:hover .member__gear,
	.member--drag .member__gear {
		--spin: 0.16s;
		transform: translateY(-3px) rotate(4deg) scale(1.3);
	}

	.member__letter {
		display: grid;
		place-items: center;
		width: 80px;
		height: 80px;
		border-radius: 50%;
		background: linear-gradient(135deg, var(--ui-accent), rgb(var(--ui-accent-rgb) / 0.55));
		color: #fff;
		font-size: 28px;
		font-weight: 800;
	}

	.member__name {
		font-size: 15px;
		font-weight: 700;
	}

	.member__role {
		color: var(--ui-accent);
		font-size: 12px;
		font-weight: 600;
		text-align: center;
		line-height: 1.3;
	}

	@media (prefers-reduced-motion: reduce) {
		.member__face,
		.member__tile img {
			transition: none;
		}
	}
</style>
