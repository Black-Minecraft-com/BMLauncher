<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { css, hsvToRgb, type Hsv } from './color.ts';

	let { value, onpick }: { value: Hsv; onpick: (next: Hsv) => void } = $props();

	const clamp = (x: number, most: number) => Math.max(0, Math.min(most, x));
	const pure = $derived(css(hsvToRgb({ h: value.h, s: 1, v: 1 })));
	const shown = $derived(css(hsvToRgb(value)));

	function where(e: PointerEvent): { x: number; y: number } {
		const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
		return { x: clamp((e.clientX - r.left) / r.width, 1), y: clamp((e.clientY - r.top) / r.height, 1) };
	}

	function field(e: PointerEvent) {
		const { x, y } = where(e);
		onpick({ h: value.h, s: x, v: 1 - y });
	}

	function strip(e: PointerEvent) {
		onpick({ ...value, h: where(e).x * 359.9 });
	}

	const held = (e: PointerEvent) => (e.currentTarget as HTMLElement).hasPointerCapture(e.pointerId);

	function press(e: PointerEvent, job: (e: PointerEvent) => void) {
		if (e.button !== 0) return;
		(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
		job(e);
	}

	const KEYS: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] };

	function keys(e: KeyboardEvent, job: (dx: number, dy: number) => void) {
		const step = KEYS[e.key];
		if (!step) return;
		e.preventDefault();
		job(...step);
	}
</script>

<div
	class="field"
	style:--pure={pure}
	role="slider"
	tabindex="0"
	aria-label={t('draw.color')}
	aria-valuenow={Math.round(value.v * 100)}
	aria-valuetext={shown}
	onpointerdown={(e) => press(e, field)}
	onpointermove={(e) => held(e) && field(e)}
	onkeydown={(e) => keys(e, (dx, dy) => onpick({ h: value.h, s: clamp(value.s + dx * 0.04, 1), v: clamp(value.v + dy * 0.04, 1) }))}
>
	<span class="knob" style:left="{value.s * 100}%" style:top="{(1 - value.v) * 100}%" style:background={shown}></span>
</div>
<div
	class="hue"
	role="slider"
	tabindex="0"
	aria-label={t('draw.hue')}
	aria-valuemin={0}
	aria-valuemax={360}
	aria-valuenow={Math.round(value.h)}
	onpointerdown={(e) => press(e, strip)}
	onpointermove={(e) => held(e) && strip(e)}
	onkeydown={(e) => keys(e, (dx, dy) => onpick({ ...value, h: (value.h + (dx + dy) * 4 + 360) % 360 }))}
>
	<span class="knob" style:left="{(value.h / 360) * 100}%" style:top="50%" style:background={pure}></span>
</div>

<style>
	.field,
	.hue {
		position: relative;
		flex-shrink: 0;
		cursor: crosshair;
		touch-action: none;
	}

	.field {
		height: var(--field-high, 112px);
		border-radius: 10px;
		background:
			linear-gradient(0deg, #000, transparent),
			linear-gradient(90deg, #fff, var(--pure));
	}

	.hue {
		height: 14px;
		border-radius: 7px;
		background: linear-gradient(90deg, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00);
	}

	.knob {
		position: absolute;
		width: 18px;
		height: 18px;
		box-sizing: border-box;
		border: 3px solid #fff;
		border-radius: 50%;
		box-shadow: 0 0 0 2px #1a0b13;
		pointer-events: none;
		transform: translate(-50%, -50%);
	}
</style>
