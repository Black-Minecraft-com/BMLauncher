<script lang="ts" module>
	const TILTS = [-4, 3, -2, 5, -3, 2, -5, 4];
	let made = 0;
</script>

<script lang="ts">
	import { PawPrint } from '@lucide/svelte';
	import type { Snippet } from 'svelte';

	let {
		checked,
		disabled = false,
		crossed = false,
		masked = false,
		onchange,
		children,
		hint
	}: {
		checked: boolean;
		disabled?: boolean;
		crossed?: boolean;
		masked?: boolean;
		onchange: (value: boolean) => void;
		children: Snippet;
		hint?: string;
	} = $props();

	const tilt = TILTS[made++ % TILTS.length];
</script>

<label class="switch" class:switch--disabled={disabled || crossed} class:switch--crossed={crossed || masked}>
	<span class="switch__text">
		<span class="switch__label">{@render children()}</span>
		{#if hint}<span class="switch__hint">{hint}</span>{/if}
	</span>
	<input
		class="switch__input"
		type="checkbox"
		role="switch"
		checked={checked && !crossed}
		disabled={disabled || crossed}
		onchange={(e) => {
			const next = e.currentTarget.checked;
			e.currentTarget.checked = checked;
			onchange(next);
		}}
	/>
	<span class="switch__track" aria-hidden="true" style:--tilt="{tilt}deg"><span class="switch__thumb"><PawPrint size={10} strokeWidth={2.6} /></span></span>
</label>

<style>
	.switch {
		position: relative;
		display: flex;
		align-items: center;
		gap: 16px;
		padding: 10px 0;
		cursor: pointer;
	}

	.switch--disabled {
		opacity: 0.5;
		cursor: default;
	}

	.switch--crossed {
		opacity: 0.75;
	}

	.switch--crossed .switch__label {
		text-decoration: line-through;
		text-decoration-thickness: 2px;
	}

	.switch--crossed .switch__track {
		position: relative;
	}

	.switch--crossed .switch__track::before,
	.switch--crossed .switch__track::after {
		content: '';
		position: absolute;
		z-index: 2;
		left: 50%;
		top: 50%;
		width: 128%;
		height: 4px;
		border-radius: 3px 1px 4px 2px;
		background: var(--ui-danger);
		box-shadow: 0 0 0 1.5px #1a0b13;
		transform: translate(-46%, -62%) rotate(22deg) skewX(-12deg);
	}

	.switch--crossed .switch__track::after {
		width: 142%;
		height: 3px;
		border-radius: 1px 4px 2px 3px;
		transform: translate(-55%, -40%) rotate(-34deg) skewX(10deg);
	}

	.switch__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.switch__label {
		color: var(--ui-text);
		font-size: 13px;
	}

	.switch__hint {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.switch__input {
		position: absolute;
		opacity: 0;
		pointer-events: none;
	}

	.switch__track {
		position: relative;
		width: 44px;
		height: 26px;
		flex-shrink: 0;
		margin-right: 3px;
		border: 2.5px solid var(--ui-ink);
		border-radius: 999px;
		background: var(--ui-chip);
		box-shadow: 3px 3px 0 var(--ui-ink);
		transform: rotate(var(--tilt, 0deg));
		transition: background-color 0.2s ease;
	}

	.switch__thumb {
		position: absolute;
		top: 50%;
		left: 2px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 18px;
		height: 18px;
		margin-top: -9px;
		border: 2px solid var(--ui-ink);
		border-radius: 50%;
		background: #d9d6de;
		color: transparent;
		transform: rotate(-35deg);
		transition:
			transform 0.38s cubic-bezier(0.34, 1.75, 0.5, 1),
			width 0.12s ease,
			background-color 0.2s ease,
			color 0.2s ease;
	}

	.switch:not(.switch--disabled):hover .switch__thumb {
		background: #fff;
	}

	.switch:not(.switch--disabled):active .switch__thumb {
		width: 21px;
	}

	.switch__input:checked + .switch__track {
		background: var(--ui-accent);
	}

	.switch__input:checked + .switch__track .switch__thumb {
		background: #fff;
		color: var(--ui-ink);
		transform: translateX(19px) rotate(12deg);
	}

	.switch:not(.switch--disabled):active .switch__input:checked + .switch__track .switch__thumb {
		transform: translateX(16px) rotate(12deg);
	}

	.switch__input:focus-visible + .switch__track {
		outline: 2px solid var(--ui-accent);
		outline-offset: 3px;
	}

	@media (prefers-reduced-motion: reduce) {
		.switch__track,
		.switch__thumb {
			transition: none;
		}
	}
</style>
