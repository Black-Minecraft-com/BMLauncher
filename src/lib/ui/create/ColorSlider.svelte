<script lang="ts">
	let {
		label,
		value,
		max,
		track,
		thumb,
		unit = '',
		oninput
	}: {
		label: string;
		value: number;
		max: number;
		track: string;
		thumb: string;
		unit?: string;
		oninput: (value: number) => void;
	} = $props();

	let rail = $state<HTMLElement | null>(null);
	let dragging = $state(false);

	function at(clientX: number): number {
		if (!rail) return value;
		const box = rail.getBoundingClientRect();
		return Math.round(Math.min(1, Math.max(0, (clientX - box.left) / box.width)) * max);
	}

	function down(e: PointerEvent & { currentTarget: HTMLElement }) {
		if (e.button !== 0) return;
		e.preventDefault();
		e.currentTarget.setPointerCapture(e.pointerId);
		e.currentTarget.focus();
		dragging = true;
		oninput(at(e.clientX));
	}

	function move(e: PointerEvent) {
		if (dragging) oninput(at(e.clientX));
	}

	function key(e: KeyboardEvent) {
		const step = e.shiftKey ? 10 : 1;
		const next =
			e.key === 'ArrowRight' || e.key === 'ArrowUp'
				? value + step
				: e.key === 'ArrowLeft' || e.key === 'ArrowDown'
					? value - step
					: e.key === 'Home'
						? 0
						: e.key === 'End'
							? max
							: null;
		if (next === null) return;
		e.preventDefault();
		oninput(Math.min(max, Math.max(0, next)));
	}
</script>

<div class="row">
	<span class="row__label">{label}</span>
	<div
		class="rail"
		class:rail--drag={dragging}
		bind:this={rail}
		role="slider"
		tabindex="0"
		aria-label={label}
		aria-valuemin={0}
		aria-valuemax={max}
		aria-valuenow={value}
		style:background={track}
		onpointerdown={down}
		onpointermove={move}
		onpointerup={() => (dragging = false)}
		onpointercancel={() => (dragging = false)}
		onkeydown={key}
	>
		<span class="thumb" style:left="{(value / max) * 100}%" style:background={thumb}></span>
	</div>
	<span class="row__value">{value}{unit}</span>
</div>

<style>
	.row {
		display: grid;
		grid-template-columns: 92px 1fr 44px;
		align-items: center;
		gap: 12px;
	}

	.row__label {
		color: var(--ui-text-muted);
		font-size: 12px;
		font-weight: 700;
	}

	.row__value {
		color: var(--ui-text-strong);
		font-size: 12px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		text-align: right;
	}

	.rail {
		position: relative;
		height: 6px;
		margin: 8px 0;
		border-radius: 999px;
		cursor: pointer;
		box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.25);
		touch-action: none;
		outline: none;
	}

	.rail::before {
		content: '';
		position: absolute;
		inset: -9px 0;
	}

	.thumb {
		position: absolute;
		top: 50%;
		width: 16px;
		height: 16px;
		border-radius: 50%;
		transform: translate(-50%, -50%);
		box-shadow:
			0 0 0 2px #fff,
			0 1px 6px rgb(0 0 0 / 0.45);
		transition: transform 0.12s ease;
		pointer-events: none;
	}

	.rail:hover .thumb,
	.rail--drag .thumb {
		transform: translate(-50%, -50%) scale(1.2);
	}

	.rail:focus-visible .thumb {
		box-shadow:
			0 0 0 2px #fff,
			0 0 0 5px var(--ui-accent, #ff6fa5);
	}
</style>
