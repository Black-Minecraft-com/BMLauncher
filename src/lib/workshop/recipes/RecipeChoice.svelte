<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { sameNeed } from './design.ts';
	import type { RecipeStudio } from './studio.svelte.ts';
	import ThingIcon from './ThingIcon.svelte';

	let { studio }: { studio: RecipeStudio } = $props();

	const PEEK = 4;
	const LISTED = 14;
	const now = $derived(studio.last === null ? null : studio.slots[studio.last]);
	const listed = (ids: readonly string[]) => ids.slice(0, LISTED).map((id) => studio.name(id)).join(', ') + (ids.length > LISTED ? '…' : '');
</script>

{#if studio.choices.length && now}
	<div class="choice" role="radiogroup" aria-label={t('recipes.fits')}>
		<span class="ask">{t('recipes.fits')}</span>
		{#each studio.choices as { need, ids } (need.group ?? need.any?.join() ?? 'one')}
			<button type="button" role="radio" aria-checked={sameNeed(need, now)} class:on={sameNeed(need, now)} use:tip={{ text: listed(ids), side: 'top' }} onclick={() => studio.broaden(need)}>
				{#each ids.slice(0, PEEK) as id (id)}<span class="mini"><ThingIcon {studio} {id} /></span>{/each}
				<span>{ids.length > 1 ? t('recipes.anyCount', { n: ids.length }) : t('recipes.onlyThis')}</span>
			</button>
		{/each}
	</div>
{/if}

<style>
	.choice {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 7px;
	}

	.ask {
		color: var(--ui-text-soft);
		font-size: 13px;
		font-weight: 600;
	}

	button {
		display: flex;
		align-items: center;
		gap: 3px;
		height: 32px;
		padding: 0 10px;
		border: 0;
		border-radius: 9px;
		background: var(--ui-field);
		color: var(--ui-text);
		font: inherit;
		font-size: 12.5px;
		font-weight: 700;
		cursor: pointer;
	}

	button:hover {
		color: var(--ui-text-strong);
	}

	.on {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
		color: var(--ui-text-strong);
	}

	.mini {
		width: 18px;
	}

	.mini + span:not(.mini) {
		margin-left: 4px;
	}
</style>
