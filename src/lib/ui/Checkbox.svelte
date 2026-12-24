<script lang="ts" module>
	const TILTS = [-6, 4, -3, 5, -4, 3];
	let made = 0;
</script>

<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		checked,
		disabled = false,
		quiet = false,
		onchange,
		children
	}: {
		checked: boolean;
		disabled?: boolean;
		quiet?: boolean;
		onchange: (value: boolean) => void;
		children: Snippet;
	} = $props();

	const tilt = TILTS[made++ % TILTS.length];
</script>

<label class="check" class:check--on={checked} class:check--disabled={disabled} style:--box-tilt="{tilt}deg">
	<input class="check__input" type="checkbox" {checked} {disabled} onchange={(e) => onchange(e.currentTarget.checked)} />
	<span class="check__box" aria-hidden="true">
		<svg class="check__mark" viewBox="0 0 16 16"><path d="M3.2 8.6 6.6 11.8 12.9 4.4" /></svg>
	</span>
	<span class="check__label" class:check__label--quiet={quiet}>{@render children()}</span>
</label>

<style>
	.check {
		display: inline-flex;
		align-items: center;
		gap: 9px;
		color: var(--ui-text-soft);
		font-size: 13px;
		cursor: pointer;
		user-select: none;
	}

	.check--disabled {
		cursor: default;
		opacity: 0.5;
	}

	.check__input {
		position: absolute;
		width: 1px;
		height: 1px;
		opacity: 0;
		pointer-events: none;
	}

	.check__box {
		display: grid;
		flex-shrink: 0;
		place-items: center;
		width: 19px;
		height: 19px;
		border: 2px solid var(--ui-ink);
		border-radius: 6px;
		background: var(--ui-surface);
		box-shadow: 2px 2px 0 var(--ui-ink);
		transform: rotate(var(--box-tilt));
		transition:
			transform 0.22s cubic-bezier(0.3, 1.6, 0.5, 1),
			background-color 0.15s ease,
			box-shadow 0.12s ease;
	}

	:global(:root.ui-straight) .check__box {
		transform: none;
	}

	.check:hover:not(.check--disabled) .check__box {
		background: var(--ui-surface-hover);
		transform: rotate(calc(var(--box-tilt) * -1)) scale(1.06);
	}

	.check--on .check__box,
	.check--on:hover:not(.check--disabled) .check__box {
		background: var(--ui-accent);
	}

	.check:active:not(.check--disabled) .check__box {
		box-shadow: 0 0 0 var(--ui-ink);
		transform: translate(2px, 2px);
	}

	.check__input:focus-visible + .check__box {
		outline: 2px solid var(--ui-accent);
		outline-offset: 3px;
	}

	.check__mark {
		width: 15px;
		height: 15px;
		overflow: visible;
		fill: none;
		stroke: var(--ui-on-accent);
		stroke-width: 2.8;
		stroke-linecap: round;
		stroke-linejoin: round;
		stroke-dasharray: 16;
		stroke-dashoffset: 16;
		transition: stroke-dashoffset 0.18s ease;
	}

	.check--on .check__mark {
		stroke-dashoffset: 0;
		animation: check-pop 0.32s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.check__label {
		min-width: 0;
	}

	.check__label--quiet {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	.check--on .check__label {
		color: var(--ui-text-strong);
	}

	@keyframes check-pop {
		0% {
			transform: scale(0.6);
		}
		100% {
			transform: scale(1);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.check__box,
		.check__mark {
			transition: none;
			animation: none;
		}
	}
</style>
