<script lang="ts">
	import { Check } from '@lucide/svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { dyeCss, dyeLight } from './dyes.ts';

	let { ids, value, label, name, onpick }: { ids: readonly string[]; value: string; label: string; name: (id: string) => string; onpick: (id: string) => void } = $props();
</script>

<div class="dyes" role="group" aria-label={label}>
	{#each ids as id (id)}
		<button type="button" class="dye" class:dye--on={id === value} style:background={dyeCss(id)} style:color={dyeLight(id) > 130 ? '#1a0b13' : '#ffffff'} aria-label={name(id)} aria-pressed={id === value} use:tip={{ text: name(id), side: 'top' }} onclick={() => onpick(id)}>
			{#if id === value}<Check size={16} strokeWidth={3.4} />{/if}
		</button>
	{/each}
</div>

<style>
	.dyes {
		display: grid;
		grid-template-columns: repeat(8, minmax(0, 1fr));
		gap: 8px;
	}

	.dye {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 30px;
		padding: 0;
		border: 0;
		border-radius: 9px;
		box-shadow: inset 0 0 0 1.5px rgb(127 127 127 / 0.5);
		cursor: pointer;
		transition: transform 0.18s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.dye:hover {
		transform: translateY(-2px);
	}

	.dye--on {
		box-shadow: var(--ui-sticker-small);
		transform: rotate(-3deg) scale(1.08);
	}
</style>
