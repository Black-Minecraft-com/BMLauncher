<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';

	let { onclick, label }: { onclick: () => void; label?: string } = $props();
</script>

<button type="button" class="mac-close" aria-label={label ?? t('common.close')} {onclick}>
	<span class="mac-close__dot">
		<svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3.8 3.8l4.4 4.4M8.2 3.8l-4.4 4.4" /></svg>
	</span>
</button>

<style>
	.mac-close {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		width: 20px;
		height: 20px;
		margin: -4px;
		padding: 0;
		border: 0;
		background: none;
		cursor: default;
	}

	.mac-close__dot {
		display: flex;
		width: 12px;
		height: 12px;
		border-radius: 50%;
		background: #ff5f57;
		box-shadow: inset 0 0 0 0.5px rgba(0, 0, 0, 0.18);
	}

	.mac-close:active .mac-close__dot {
		background: #bf4942;
	}

	.mac-close svg {
		width: 12px;
		height: 12px;
		opacity: 0;
		fill: none;
		stroke: rgba(70, 0, 0, 0.75);
		stroke-width: 1.3;
		stroke-linecap: round;
	}

	.mac-close:hover svg,
	.mac-close:focus-visible svg {
		opacity: 1;
	}

	.mac-close:focus-visible {
		outline: none;
	}

	.mac-close:focus-visible .mac-close__dot {
		box-shadow: 0 0 0 2px var(--ui-accent, #7aa2ff);
	}
</style>
