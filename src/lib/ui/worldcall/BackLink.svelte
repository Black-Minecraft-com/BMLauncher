<script lang="ts">
	import { ArrowLeft } from '@lucide/svelte';

	let { text, onclick, disabled = false }: { text: string; onclick: () => void; disabled?: boolean } = $props();
</script>

<button type="button" {disabled} {onclick}><ArrowLeft size={16} />{text}</button>

<style>
	button { display: flex; align-items: center; gap: 8px; width: fit-content; max-width: 100%; margin-bottom: 4px; padding: 6px 8px 6px 4px; border: 0; border-radius: 8px; background: none; color: var(--ui-text-strong); font: inherit; font-size: 14px; font-weight: 750; text-align: left; cursor: pointer; transition: color .15s; }
	button:hover:not(:disabled) { color: var(--ui-accent); }
	button:disabled { opacity: .5; cursor: default; }
</style>
