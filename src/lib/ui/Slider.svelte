<script lang="ts">
	import { tip } from '#lib/ui/tooltip.ts';

	type Segment = { from: number; to: number; tone: string; label: string };
	type Tick = { at: number; label?: string };

	let {
		value,
		min,
		max,
		limit,
		lockedLabel = '',
		step,
		label,
		valueText,
		tone,
		segments = [],
		ticks = [],
		free = false,
		slim = false,
		disabled = false,
		oninput,
		onchange
	}: {
		value: number;
		min: number;
		max: number;
		limit?: number;
		lockedLabel?: string;
		step: number;
		label: string;
		valueText: string;
		tone: string;
		segments?: Segment[];
		ticks?: Tick[];
		free?: boolean;
		slim?: boolean;
		disabled?: boolean;
		oninput: (value: number) => void;
		onchange: (value: number) => void;
	} = $props();

	const PAGE_STEPS = 4;

	let rail = $state<HTMLElement | null>(null);
	let dragging = $state(false);
	let picked = 0;

	const span = $derived(Math.max(step, max - min));
	const top = $derived(Math.min(max, limit ?? max));

	function percent(v: number): number {
		return ((Math.min(max, Math.max(min, v)) - min) / span) * 100;
	}

	function snap(v: number): number {
		return Math.min(top, Math.max(min, Math.round(v / step) * step));
	}

	function at(clientX: number): number {
		if (!rail) return value;
		const box = rail.getBoundingClientRect();
		return snap(min + ((clientX - box.left) / box.width) * span);
	}

	function move(next: number) {
		picked = next;
		oninput(next);
	}

	function down(e: PointerEvent & { currentTarget: HTMLElement }) {
		if (disabled || e.button !== 0) return;
		e.preventDefault();
		e.currentTarget.setPointerCapture(e.pointerId);
		e.currentTarget.focus();
		dragging = true;
		move(at(e.clientX));
	}

	function up() {
		if (!dragging) return;
		dragging = false;
		onchange(picked);
	}

	function key(e: KeyboardEvent) {
		if (disabled) return;
		const moves: Record<string, number> = {
			ArrowLeft: value - step,
			ArrowDown: value - step,
			ArrowRight: value + step,
			ArrowUp: value + step,
			PageDown: value - step * PAGE_STEPS,
			PageUp: value + step * PAGE_STEPS,
			Home: min,
			End: top
		};
		if (!(e.key in moves)) return;
		e.preventDefault();
		move(snap(moves[e.key]));
		onchange(picked);
	}
</script>

<div class="slider" class:slider--free={free} class:slider--slim={slim} class:slider--disabled={disabled} class:slider--dragging={dragging} style:--tone={tone}>
	<div
		class="slider__hit"
		role="slider"
		tabindex={disabled ? -1 : 0}
		aria-label={label}
		aria-valuemin={min}
		aria-valuemax={top}
		aria-valuenow={value}
		aria-valuetext={valueText}
		aria-disabled={disabled}
		onpointerdown={down}
		onpointermove={(e) => dragging && move(at(e.clientX))}
		onpointerup={up}
		onpointercancel={up}
		onkeydown={key}
	>
		<div class="slider__rail" bind:this={rail}>
			<div class="slider__track">
				{#each segments as s, i (i)}
					{#if percent(s.to) > percent(s.from)}
						<span
							class="slider__zone"
							style:left="{percent(s.from)}%"
							style:width="{percent(s.to) - percent(s.from)}%"
							style:--zone={s.tone}
							use:tip={{ text: s.label, side: 'top' }}
						></span>
					{/if}
				{/each}
				{#if top < max}
					<span class="slider__locked" style:left="{percent(top)}%" use:tip={{ text: lockedLabel, side: 'top' }}></span>
				{/if}
				{#if free}
					<span class="slider__free" style:width="{percent(top)}%"></span>
				{:else}
					<span class="slider__fill" style:width="{percent(value)}%"></span>
				{/if}
				{#each ticks as tick (tick.at)}
					<span class="slider__mark" class:slider__mark--major={tick.label} style:left="{percent(tick.at)}%"></span>
				{/each}
			</div>
			{#if !free}
				<span class="slider__thumb" style:left="{percent(value)}%">
					{#if !slim}<span class="slider__bubble">{valueText}</span>{/if}
				</span>
			{/if}
		</div>
	</div>
	{#if !slim}
		<div class="slider__scale" aria-hidden="true">
			{#each ticks as tick (tick.at)}
				{#if tick.label}
					<span class="slider__tick" style:left="{percent(tick.at)}%">{tick.label}</span>
				{/if}
			{/each}
		</div>
	{/if}
</div>

<style>
	.slider {
		padding: 30px 22px 0;
	}

	.slider--disabled {
		opacity: 0.6;
	}

	.slider__hit {
		padding: 8px 0;
		cursor: pointer;
		outline: none;
		touch-action: none;
	}

	.slider--disabled .slider__hit {
		cursor: default;
	}

	.slider__rail {
		position: relative;
		height: 20px;
	}

	.slider__track {
		position: absolute;
		inset: 0;
		overflow: hidden;
		border-radius: 6px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	.slider__zone {
		position: absolute;
		top: 0;
		bottom: 0;
		background: color-mix(in srgb, var(--zone) 34%, transparent);
		transition:
			left 0.2s ease,
			width 0.2s ease;
	}

	.slider__zone + .slider__zone {
		box-shadow: inset 1px 0 0 var(--ui-bg);
	}

	.slider__locked {
		position: absolute;
		top: 0;
		right: 0;
		bottom: 0;
		box-shadow: inset 2px 0 0 color-mix(in srgb, var(--ui-text-strong) 55%, transparent);
		background: repeating-linear-gradient(-45deg, color-mix(in srgb, var(--ui-text-strong) 22%, transparent) 0 3px, transparent 3px 8px);
		cursor: not-allowed;
	}

	.slider__fill {
		position: absolute;
		top: 0;
		bottom: 0;
		left: 0;
		background: var(--tone);
		pointer-events: none;
		transition:
			width 0.15s ease,
			background-color 0.2s ease;
	}

	.slider__mark {
		position: absolute;
		bottom: 0;
		width: 1px;
		height: 6px;
		background: color-mix(in srgb, var(--ui-text-strong) 40%, transparent);
		pointer-events: none;
		transform: translateX(-50%);
	}

	.slider__mark--major {
		width: 2px;
		height: 100%;
		background: color-mix(in srgb, var(--ui-text-strong) 60%, transparent);
	}

	.slider__thumb {
		position: absolute;
		top: 50%;
		width: 28px;
		height: 28px;
		border: 4px solid var(--tone);
		border-radius: 50%;
		background: #fff;
		box-shadow: 0 2px 8px rgb(0 0 0 / 0.35);
		transform: translate(-50%, -50%);
		transition:
			left 0.15s ease,
			border-color 0.2s ease,
			transform 0.12s ease;
	}

	.slider__hit:hover .slider__thumb,
	.slider__hit:focus-visible .slider__thumb,
	.slider--dragging .slider__thumb {
		transform: translate(-50%, -50%) scale(1.15);
	}

	.slider__hit:focus-visible .slider__thumb {
		box-shadow: 0 0 0 4px var(--ui-accent-tint);
	}

	.slider--dragging .slider__thumb,
	.slider--dragging .slider__fill {
		transition: none;
	}

	.slider__bubble {
		position: absolute;
		bottom: calc(100% + 7px);
		left: 50%;
		padding: 2px 8px;
		border-radius: 8px;
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-text-strong);
		font-size: 12px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
		transform: translateX(-50%);
	}

	.slider--slim {
		padding: 0 8px;
	}

	.slider--slim .slider__rail {
		height: 6px;
	}

	.slider--slim .slider__track {
		border-radius: 3px;
	}

	.slider--slim .slider__thumb {
		width: 16px;
		height: 16px;
		border-width: 3px;
	}

	.slider--slim .slider__hit:is(:hover, :focus-visible) .slider__thumb,
	.slider--slim.slider--dragging .slider__thumb {
		transform: translate(-50%, -50%);
	}

	.slider--free {
		padding-top: 6px;
	}

	.slider--free .slider__zone {
		display: none;
	}

	.slider__free {
		position: absolute;
		top: 0;
		bottom: 0;
		left: 0;
		background: repeating-linear-gradient(-45deg, #4fbf86 0 8px, color-mix(in srgb, #4fbf86 45%, transparent) 8px 16px);
		pointer-events: none;
	}

	.slider__hit:focus-visible .slider__track {
		box-shadow: 0 0 0 3px var(--ui-accent-tint);
	}

	.slider__scale {
		position: relative;
		height: 22px;
	}

	.slider__tick {
		position: absolute;
		top: 2px;
		color: var(--ui-text-muted);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
		transform: translateX(-50%);
	}

	@media (prefers-reduced-motion: reduce) {
		.slider__zone,
		.slider__fill,
		.slider__thumb {
			transition: none;
		}
	}
</style>
