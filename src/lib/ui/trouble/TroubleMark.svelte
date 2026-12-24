<script lang="ts">
	import { Wrench } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '../tooltip.ts';
	import { trouble } from './trouble.svelte.ts';

	let { rowId }: { rowId: string | null | undefined } = $props();

	const broken = $derived(!!rowId && !!trouble.of(rowId));
</script>

{#if broken && rowId}
	<button type="button" class="mark" aria-label={t('trouble.mark')} use:tip={{ text: t('trouble.mark'), side: 'top' }} onclick={() => trouble.open(rowId)}>
		<Wrench size={15} />
	</button>
{/if}

<style>
	.mark {
		display: grid;
		flex-shrink: 0;
		place-items: center;
		width: 32px;
		height: 32px;
		padding: 0;
		border: 0;
		border-radius: 10px;
		background: color-mix(in srgb, var(--ui-danger) 20%, transparent);
		color: var(--ui-danger);
		cursor: pointer;
	}

	.mark:hover {
		background: color-mix(in srgb, var(--ui-danger) 32%, transparent);
	}
</style>
