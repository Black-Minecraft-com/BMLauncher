<script lang="ts">
	import { PawPrint } from '@lucide/svelte';
	import { purr } from './purr.ts';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { PixelCat } from './pixel3d.ts';
	import { tilted } from '../tilt';
	import { closeHover } from '../closeHover.svelte.ts';
	import { playHover } from '../playHover.svelte.ts';
	import { padMode } from '../padMode.svelte.ts';
	import { untrack } from 'svelte';

	let {
		size = 120,
		follow = false,
		pet = false,
		onpet
	}: { size?: number; follow?: boolean; pet?: boolean; onpet?: (count: number) => void } = $props();

	let el = $state<SVGSVGElement>();
	let host = $state<HTMLSpanElement>();
	let cat = $state.raw<PixelCat | null>(null);
	let failed = $state(false);
	let coat = $state(0);
	const solid = $derived(!failed);

	$effect(() => {
		if (!solid) return;
		const root = document.documentElement;
		const look = () => `${root.style.getPropertyValue('--pal-dark')}|${root.style.getPropertyValue('--pal-light')}|${root.dataset.theme ?? ''}`;
		let worn = look();
		const watch = new MutationObserver(() => {
			const next = look();
			if (next === worn) return;
			worn = next;
			coat++;
		});
		watch.observe(root, { attributes: true, attributeFilter: ['style', 'data-theme'] });
		return () => watch.disconnect();
	});

	$effect(() => {
		void coat;
		if (!solid || !host) return;
		const into = host;
		const eyesFollow = follow;
		let gone = false;
		let made: PixelCat | null = null;
		import('./pixel3d.ts')
			.then(({ mountPixel }) => {
				if (gone) return;
				made = mountPixel(into, { follow: eyesFollow, pet: false, bust: true });
				cat = made;
			})
			.catch(() => {
				cat = null;
				failed = true;
			});
		return () => {
			gone = true;
			made?.destroy();
			cat = null;
		};
	});
	const wary = $derived(closeHover.on);
	$effect(() => cat?.wary(wary));

	const LEAP_MS = 900;
	const eager = $derived(playHover.on);
	let leaping = $state(false);
	let leapsSeen = playHover.leaps;
	$effect(() => cat?.eager(eager));
	$effect(() => {
		if (playHover.leaps === leapsSeen) return;
		leapsSeen = playHover.leaps;
		leaping = true;
		untrack(() => cat)?.cheer();
		const timer = setTimeout(() => (leaping = false), LEAP_MS);
		return () => clearTimeout(timer);
	});

	let rx = $state(0);
	let ry = $state(0);

	function onMove(e: PointerEvent) {
		aim(e.clientX, e.clientY);
	}

	function aim(x: number, y: number) {
		if (!follow || !el) return;
		const r = el.getBoundingClientRect();
		rx = Math.max(-1, Math.min(1, ((x - (r.left + r.width / 2)) / innerWidth) * 2));
		ry = Math.max(-1, Math.min(1, ((y - (r.top + r.height / 2)) / innerHeight) * 2));
	}

	$effect(() => {
		if (!follow || !padMode.family || !el) return;
		const model = cat;
		let frame = 0;
		function update() {
			if (frame) return;
			frame = requestAnimationFrame(() => {
				frame = 0;
				const target = document.activeElement;
				if (!padMode.family || !target || target === document.body) return;
				const box = target.getBoundingClientRect();
				aim(box.left + box.width / 2, box.top + box.height / 2);
				model?.look(rx, ry);
			});
		}
		update();
		document.addEventListener('focusin', update);
		document.addEventListener('scroll', update, true);
		window.addEventListener('resize', update);
		return () => {
			cancelAnimationFrame(frame);
			document.removeEventListener('focusin', update);
			document.removeEventListener('scroll', update, true);
			window.removeEventListener('resize', update);
		};
	});

	const LINES = 8;

	let pets = $state(0);
	let bump = $state(0);
	let happy = $state(false);
	let holding = $state(false);
	let line = $state('');
	let lineKey = $state(0);
	let paws = $state<{ id: number; x: number; y: number; r: number }[]>([]);

	let pawId = 0;
	let happyTimer: ReturnType<typeof setTimeout> | undefined;
	let lineTimer: ReturnType<typeof setTimeout> | undefined;
	let holdTimer: ReturnType<typeof setTimeout> | undefined;
	let held = false;

	function say(text: string, ms = 2600) {
		clearTimeout(lineTimer);
		line = text;
		lineKey++;
		lineTimer = setTimeout(() => (line = ''), ms);
	}

	function pawAt(x: number, y: number, n: number) {
		for (let i = 0; i < n; i++) {
			const id = ++pawId;
			paws = [...paws, { id, x: x + (Math.random() - 0.5) * 30, y, r: (Math.random() - 0.5) * 50 }];
			setTimeout(() => (paws = paws.filter((p) => p.id !== id)), 1300);
		}
	}

	function local(e: PointerEvent | MouseEvent) {
		const box = (e.currentTarget as HTMLElement).getBoundingClientRect();
		return { x: e.clientX - box.left, y: e.clientY - box.top };
	}

	function down(e: PointerEvent) {
		if (e.button !== 0) return;
		held = false;
		clearTimeout(holdTimer);
		const at = local(e);
		holdTimer = setTimeout(() => {
			held = true;
			holding = true;
			happy = true;
			purr(true);
			say(t('pixel.hold'), 3400);
			pawAt(at.x, at.y, 3);
		}, 450);
	}

	function up() {
		clearTimeout(holdTimer);
		if (holding) {
			holding = false;
			clearTimeout(happyTimer);
			happyTimer = setTimeout(() => (happy = false), 900);
		}
	}

	function click(e: MouseEvent) {
		if (held) {
			held = false;
			return;
		}
		pets++;
		onpet?.(pets);
		cat?.pet();
		bump++;
		happy = true;
		clearTimeout(happyTimer);
		happyTimer = setTimeout(() => (happy = false), 1300);
		purr();
		const at = e.detail === 0 ? { x: size / 2, y: size / 3 } : local(e);
		pawAt(at.x, at.y, pets % 5 === 0 ? 3 : 1);
		if (pets === 10) say(t('pixel.pet10'), 3200);
		else if (pets === 20) say(t('pixel.pet20'), 3600);
		else say(t(`pixel.line.${((pets - 1) % LINES) + 1}`));
	}
</script>

<svelte:window onpointermove={onMove} onpointerup={up} onpointercancel={up} />

{#snippet face()}
	{#if solid}<span class="solid" bind:this={host}></span>{/if}
	<svg
		class:pixel--gone={solid}
		bind:this={el}
		class="pixel"
		class:pixel--happy={happy || leaping}
		class:pixel--eager={eager}
		class:pixel--hold={holding}
		class:pixel--wary={wary}
		width={size}
		height={size}
		viewBox="0 0 200 200"
		aria-hidden="true"
		style:--rx={rx}
		style:--ry={ry}
	>
		<g class="head">
			<path class="ear ear--l" d="M50 82 L44 26 L94 46 Z" />
			<path class="ear ear--r" d="M150 82 L156 26 L106 46 Z" />
			<path class="ear-in" d="M56 66 L53 40 L78 50 Z" />
			<path class="ear-in" d="M144 66 L147 40 L122 50 Z" />
			<circle class="skull" cx="100" cy="114" r="70" />
			<g class="face">
				<ellipse class="cheek" cx="64" cy="134" rx="14" ry="8" />
				<ellipse class="cheek" cx="136" cy="134" rx="14" ry="8" />
				<g class="eyes">
					{#each [76, 124] as cx (cx)}
						<g class="eye-open">
							<ellipse class="eye-white" {cx} cy="105" rx="13" ry="12" transform="rotate({cx < 100 ? -14 : 14} {cx} 105)" />
							<g class="pupil">
								<ellipse class="pupil-dark" {cx} cy="106" rx="5" ry="8.5" />
								<circle class="pupil-shine" cx={cx + 2.5} cy="101.5" r="2.2" />
							</g>
						</g>
					{/each}
				</g>
				<g class="eyes-happy">
					<path class="eye" d="M64 110 q12 -15 24 0" />
					<path class="eye" d="M112 110 q12 -15 24 0" />
				</g>
				<path class="nose" d="M92 124 h16 l-8 8 z" />
				<path class="mouth" d="M88 134 Q100 154 112 134 Z" />
				<ellipse class="tongue" cx="100" cy="144" rx="5.5" ry="3.5" />
				<path class="line whiskers" d="M33 126 l28 6 M35 146 l26 -7 M167 126 l-28 6 M165 146 l-26 -7" />
			</g>
		</g>
	</svg>
{/snippet}

{#if pet}
	<button
		type="button"
		class="pet"
		class:pet--hold={holding}
		class:nod={eager && !leaping && !solid}
		class:leap={leaping}
		aria-label={t('pixel.aria')}
		onpointerdown={down}
		onclick={click}
		oncontextmenu={(e) => holding && e.preventDefault()}
	>
		{#key bump}
			<span class="squish" class:squish--go={bump > 0}>{@render face()}</span>
		{/key}
		{#each paws as p (p.id)}
			<span class="paw" style:left="{p.x}px" style:top="{p.y}px" style:--r="{p.r}deg"><PawPrint size={18} /></span>
		{/each}
		{#if line}
			{#key lineKey}
				<span class="bubble" use:tilted={2.8}>{line}</span>
			{/key}
		{/if}
	</button>
{:else}
	<span class="still">{@render face()}</span>
{/if}

<style>
	.pixel {
		--px-line: var(--ui-accent);
		--px-eye: var(--ui-accent);
		--px-nose: var(--ui-accent);
		--px-fur: color-mix(in srgb, var(--ui-accent) 16%, #1d1a1e);
		--px-inner: color-mix(in srgb, var(--ui-accent) 55%, #1d1a1e);
		--px-blush: color-mix(in srgb, var(--ui-accent) 80%, #1d1a1e);
		--px-dark: #221a20;
		--px-shine: #fff;
		display: block;
		overflow: visible;
	}

	:global(:root[data-theme='light']) .pixel {
		--px-fur: color-mix(in srgb, var(--ui-accent) 14%, #fbf4f7);
		--px-inner: color-mix(in srgb, var(--ui-accent) 50%, #fbf4f7);
		--px-blush: color-mix(in srgb, var(--ui-accent) 70%, #fbf4f7);
	}

	.pixel--gone {
		visibility: hidden;
	}

	.solid {
		position: absolute;
		inset: -8%;
		display: block;
		pointer-events: none;
	}

	.still {
		position: relative;
		display: inline-block;
		vertical-align: middle;
	}

	.head {
		transform-box: fill-box;
		transform-origin: 50% 70%;
		transform: translate(calc(var(--rx) * 5px), calc(var(--ry) * 4px)) rotate(calc(var(--rx) * 7deg));
		transition: transform 0.5s cubic-bezier(0.2, 0.7, 0.2, 1);
	}

	.face {
		transform: translate(calc(var(--rx) * 6px), calc(var(--ry) * 5px));
		transition: transform 0.5s cubic-bezier(0.2, 0.7, 0.2, 1);
	}

	.skull,
	.ear,
	.eye,
	.nose,
	.line {
		stroke: var(--px-line);
		stroke-width: 9;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.skull {
		fill: var(--px-fur);
	}

	.ear {
		fill: var(--px-fur);
		transform-box: fill-box;
	}

	.ear--l {
		transform-origin: 100% 100%;
	}

	.ear--r {
		transform-origin: 0% 100%;
		animation: twitch 7s ease-in-out infinite;
	}

	.ear-in {
		fill: var(--px-inner);
	}

	.eye {
		fill: none;
	}

	.eye-open {
		transform-box: fill-box;
		transform-origin: 50% 50%;
		animation: blink 5.5s ease-in-out infinite;
	}

	.eye-open:last-child {
		animation-delay: 0.04s;
	}

	.eye-white {
		fill: var(--px-eye);
	}

	.pupil {
		transform: translate(calc(var(--rx) * 4px), calc(var(--ry) * 2.5px));
		transition: transform 0.35s cubic-bezier(0.2, 0.7, 0.2, 1);
	}

	.pupil-dark {
		fill: var(--px-dark);
		transform-box: fill-box;
		transform-origin: center;
		transition: transform 0.3s ease;
	}

	.pupil-shine {
		fill: var(--px-shine);
	}

	.eyes {
		transform-box: fill-box;
		transform-origin: 50% 50%;
	}

	.pixel--eager .eyes {
		transform: scale(1.16);
	}

	.pixel--eager .pupil-dark {
		transform: scale(1.5, 1.2);
	}

	.nod,
	.leap {
		transform-origin: 50% 92%;
	}

	.nod {
		animation: nod 1.7s ease-in-out 3;
	}

	.leap {
		animation: leap 0.9s cubic-bezier(0.3, 0.6, 0.4, 1);
	}

	@keyframes nod {
		0%,
		24%,
		48%,
		100% {
			transform: none;
		}
		12%,
		36% {
			transform: translateY(5px) scale(1.02, 0.94);
		}
	}

	@keyframes leap {
		0% {
			transform: translateY(3px) scale(1.12, 0.8);
		}
		28% {
			transform: translateY(-5px) scale(0.96, 1.02);
		}
		48% {
			transform: translateY(2px) scale(1.1, 0.86);
		}
		68% {
			transform: translateY(-3px) scale(0.98, 1.01);
		}
		86% {
			transform: translateY(1px) scale(1.04, 0.95);
		}
		100% {
			transform: none;
		}
	}

	.pixel--wary .eyes {
		transform: scaleY(0.42);
	}

	.eyes,
	.eyes-happy {
		transition: opacity 0.12s ease;
	}

	.eyes-happy {
		opacity: 0;
	}

	:global(.pet:hover) .pupil-dark {
		transform: scale(1.18);
	}

	.mouth {
		fill: var(--px-dark);
		stroke: var(--px-line);
		stroke-width: 6;
		stroke-linejoin: round;
	}

	.tongue {
		fill: var(--px-blush);
	}

	.nose {
		fill: var(--px-nose);
		stroke-width: 6;
	}

	.line {
		fill: none;
		stroke-width: 7;
	}

	.whiskers {
		stroke-width: 6;
	}

	.cheek {
		fill: var(--px-inner);
		transform-box: fill-box;
		transform-origin: center;
		transition:
			fill 0.3s ease,
			transform 0.3s ease;
	}

	.pixel--happy .cheek {
		fill: var(--px-blush);
		transform: scale(1.18);
	}

	.pixel--happy .ear--l {
		animation: wiggle-l 0.5s ease-in-out 2;
	}

	.pixel--happy .ear--r {
		animation: wiggle-r 0.5s ease-in-out 2;
	}

	.pixel--happy .eyes {
		opacity: 0;
	}

	.pixel--happy .eyes-happy {
		opacity: 1;
	}

	.pixel--hold .head {
		animation: purr-shake 0.12s linear infinite;
	}

	@keyframes twitch {
		0%,
		88%,
		96%,
		100% {
			transform: none;
		}
		90% {
			transform: rotate(-12deg);
		}
		93% {
			transform: rotate(4deg);
		}
	}

	@keyframes blink {
		0%,
		90%,
		96%,
		100% {
			transform: none;
		}
		93% {
			transform: scaleY(0.08);
		}
	}

	@keyframes wiggle-l {
		50% {
			transform: rotate(14deg);
		}
	}

	@keyframes wiggle-r {
		50% {
			transform: rotate(-14deg);
		}
	}

	@keyframes purr-shake {
		25% {
			transform: translate(0.8px, 0) rotate(0.6deg);
		}
		75% {
			transform: translate(-0.8px, 0) rotate(-0.6deg);
		}
	}

	.pet {
		position: relative;
		display: inline-block;
		padding: 0;
		border: 0;
		background: none;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		user-select: none;
	}

	.pet--hold {
		cursor: grabbing;
	}

	.pet:focus-visible {
		outline: none;
	}

	.squish {
		position: relative;
		display: block;
		transform-origin: 50% 90%;
		transition: transform 0.3s cubic-bezier(0.2, 0.8, 0.2, 1);
	}

	.pet:hover .squish {
		transform: scale(1.04) translateY(-2px);
	}

	.squish--go {
		animation: squish 0.55s cubic-bezier(0.3, 0.7, 0.3, 1);
	}

	@keyframes squish {
		0% {
			transform: none;
		}
		25% {
			transform: scale(1.1, 0.88);
		}
		55% {
			transform: scale(0.96, 1.06) translateY(-4px);
		}
		100% {
			transform: none;
		}
	}

	.paw {
		position: absolute;
		z-index: 2;
		color: var(--ui-accent);
		filter: drop-shadow(1px 1px 0 var(--ui-ink)) drop-shadow(-1px -1px 0 var(--ui-ink));
		pointer-events: none;
		transform: translate(-50%, -50%);
		animation: paw 1.3s cubic-bezier(0.2, 0.7, 0.3, 1) forwards;
	}

	@keyframes paw {
		0% {
			opacity: 0;
			transform: translate(-50%, -50%) scale(0.4) rotate(var(--r));
		}
		15% {
			opacity: 1;
			transform: translate(-50%, -70%) scale(1.1) rotate(var(--r));
		}
		100% {
			opacity: 0;
			transform: translate(-50%, -260%) scale(0.8) rotate(calc(var(--r) * 1.6));
		}
	}

	.bubble {
		position: absolute;
		bottom: 86%;
		left: 70%;
		z-index: 3;
		width: max-content;
		max-width: 230px;
		padding: 9px 15px 10px;
		border: 2.5px solid var(--ui-ink);
		border-radius: 12px;
		background: var(--ui-accent);
		box-shadow: var(--drop, 4px) 4px 0 var(--ui-ink);
		color: var(--ui-on-accent);
		font-size: 13.5px;
		font-weight: 700;
		line-height: 1.4;
		text-align: left;
		pointer-events: none;
		transform: rotate(var(--tilt, -2.5deg));
		transform-origin: 0 100%;
		animation: bubble 0.34s cubic-bezier(0.3, 1.7, 0.5, 1) both;
	}

	@keyframes bubble {
		from {
			opacity: 0;
			transform: translateY(6px) scale(0.9);
		}
	}

	@media (max-width: 640px) {
		.bubble {
			left: 50%;
			bottom: 100%;
			border-radius: 14px;
			transform: translateX(-50%);
			transform-origin: 50% 100%;
			animation-name: bubble-c;
		}

		@keyframes bubble-c {
			from {
				opacity: 0;
				transform: translateX(-50%) translateY(6px) scale(0.9);
			}
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.head,
		.face {
			transform: none;
		}

		.nod,
		.leap,
		.ear--r,
		.eye-open,
		.squish--go,
		.pixel--hold .head {
			animation: none;
		}
	}
</style>
