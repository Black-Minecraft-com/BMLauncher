<script lang="ts">
	import RestNote from './stage/RestNote.svelte';
	import { onMount } from 'svelte';
	import type { Variant } from './api';
	import type { Outfit } from './cosmetics/catalog';
	import { isDark } from './darkness';
	import type { Activity } from './life';
	import type { StageView } from './skinUi.svelte.ts';
	import FxLayer from './stage/FxLayer.svelte';
	import { StageScene } from './stage/scene.svelte.ts';
	import { studioPrefs } from './studioPrefs.svelte';
	import { windowAway } from '../ui/windowAway.svelte';

	let {
		skin,
		variant,
		cape = null,
		wings = false,
		pullable = false,
		outfit = {},
		paused = false,
		lively = true,
		rare = false,
		calm = false,
		roams = false,
		snug = false,
		zoomable = false,
		remember,
		onshy,
		ontap,
		hint = ''
	}: { skin: string | null; variant: Variant; cape?: string | null; wings?: boolean; pullable?: boolean; outfit?: Outfit; paused?: boolean; lively?: boolean; rare?: boolean; calm?: boolean; roams?: boolean; snug?: boolean; zoomable?: boolean; remember?: StageView; onshy?: () => void; ontap?: () => void; hint?: string } =
		$props();

	const scene = new StageScene({
		get skin() {
			return skin;
		},
		get variant() {
			return variant;
		},
		get cape() {
			return cape;
		},
		get wings() {
			return wings;
		},
		get pullable() {
			return pullable;
		},
		get outfit() {
			return outfit;
		},
		get lively() {
			return lively;
		},
		get rare() {
			return rare;
		},
		get calm() {
			return calm;
		},
		get roams() {
			return roams;
		},
		get snug() {
			return snug;
		},
		get zoomable() {
			return zoomable;
		},
		get remember() {
			return remember;
		},
		get onshy() {
			return onshy;
		},
		get ontap() {
			return ontap;
		}
	});
	const { combo, effects, motion, textures } = scene;

	let box: HTMLDivElement;
	let canvas: HTMLCanvasElement;
	let shadow: HTMLDivElement;
	let dark = $state(false);

	$effect(() => {
		const u = skin;
		let alive = true;
		void isDark(u).then((d) => {
			if (alive) dark = d;
		});
		return () => {
			alive = false;
		};
	});

	$effect(() => {
		void skin;
		void variant;
		void cape;
		void scene.sync();
	});

	$effect(() => {
		void wings;
		scene.wear();
	});

	$effect(() => {
		void scene.dress(outfit);
	});

	$effect(() => {
		scene.rest(paused || windowAway.on || windowAway.resting);
	});

	onMount(() => scene.mount({ box, canvas, shadow }));

	export function dance() {
		scene.play('*dance');
	}

	export function activity(kind: Activity | null) {
		scene.activity(kind);
	}

	export function perform(name: string) {
		scene.perform(name);
	}

	export function party(on: boolean) {
		scene.party(on);
	}

	export function tempo(x: number) {
		scene.tempo(x);
	}

	export function face(back: boolean) {
		scene.face(back);
	}

	export function freeze(on: boolean) {
		scene.freeze(on);
	}
</script>

<svelte:window
	onpointermove={(e) => scene.look(e)}
	onpointerout={(e) => {
		if (!e.relatedTarget) scene.pointerLeft();
	}}
	onblur={() => scene.forget()}
/>

<div class="stage" class:stage--ready={textures.ready} class:stage--flown={scene.flown} class:stage--dark={dark && zoomable && studioPrefs.backdrop} bind:this={box}>
	<div class="stage__shadow" aria-hidden="true" bind:this={shadow}></div>
	<canvas
		bind:this={canvas}
		class="stage__canvas"
		class:stage__canvas--drag={motion.dragging || scene.pulling}
		oncontextmenu={(e) => pullable && e.preventDefault()}
		onpointerdown={(e) => scene.grab(e)}
		onpointermove={(e) => scene.drag(e)}
		onpointerup={(e) => scene.drop(e)}
		onpointercancel={(e) => scene.drop(e)}
	></canvas>
	<FxLayer list={effects.list} />
	<RestNote />
	{#if combo.count >= 3}<span class="combo-hint" aria-hidden="true">×{combo.count}</span>{/if}
	{#if hint}<span class="stage__hint">{hint}</span>{/if}
</div>

<style>
	.stage {
		position: relative;
		width: 100%;
		height: 100%;
		min-height: 0;
		opacity: 0;
		transform: translateY(6px);
		transition:
			opacity 0.4s ease,
			background-color 0.4s ease,
			transform 0.5s cubic-bezier(0.2, 0.8, 0.2, 1);
	}

	.stage--ready {
		opacity: 1;
		transform: none;
	}

	:global(.flyway) {
		overflow: visible !important;
	}

	:global(.flyway-top) {
		z-index: 2 !important;
	}

	.stage--flown {
		transition: none;
	}

	.stage--dark {
		border-radius: 22px;
		background: rgb(200 205 215 / 0.5);
	}

	.stage__canvas {
		position: relative;
		display: block;
		width: 100%;
		height: 100%;
		cursor: grab;
		touch-action: none;
	}

	.stage__canvas--drag {
		cursor: grabbing;
	}

	.stage__shadow {
		position: absolute;
		left: 0;
		top: 0;
		width: 0;
		height: 0;
		opacity: 0;
		border-radius: 50%;
		background: radial-gradient(closest-side, rgb(0 0 0 / 0.55), rgb(0 0 0 / 0.22) 55%, rgb(0 0 0 / 0));
		pointer-events: none;
	}

	.combo-hint {
		position: absolute;
		top: 4px;
		right: 8px;
		color: var(--ui-accent);
		font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace;
		font-size: 15px;
		font-weight: 800;
		pointer-events: none;
	}

	.stage__hint {
		position: absolute;
		left: 0;
		right: 0;
		bottom: 0;
		text-align: center;
		color: var(--ui-text-muted);
		font-size: 12px;
		pointer-events: none;
	}

	@media (max-width: 1100px), (max-height: 760px) {
		.stage__hint {
			display: none;
		}
	}
</style>
