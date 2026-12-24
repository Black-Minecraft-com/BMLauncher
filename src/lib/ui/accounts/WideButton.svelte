<script lang="ts">
	import type { Snippet } from 'svelte';

	let { type = 'button', disabled = false, onclick, children }: { type?: 'button' | 'submit'; disabled?: boolean; onclick?: () => void; children: Snippet } = $props();
</script>

<button {type} class="ms" {disabled} {onclick}>
	{@render children()}
</button>

<style>
	.ms {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		width: 100%;
		padding: 13px 16px;
		border: 0;
		border-radius: 13px;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
		font: inherit;
		font-size: 15px;
		font-weight: 700;
		cursor: pointer;
		transition:
			background-color 0.12s ease,
			transform 0.12s ease;
	}

	.ms:hover:not(:disabled) {
		background: var(--ui-accent-hover);
		color: var(--ui-on-accent-hover);
	}

	.ms:active:not(:disabled) {
		transform: scale(0.985);
	}

	.ms:disabled {
		opacity: 0.75;
		cursor: default;
	}
</style>
