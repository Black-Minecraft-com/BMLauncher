<script lang="ts">
	import { ExternalLink } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import AboutBlock from './AboutBlock.svelte';
	import { THANKS, THANKS_GROUPS } from './team.ts';
</script>

<AboutBlock title={t('about.thanks')}>
	<PixelSays>{t('about.thanksText')}</PixelSays>
	{#each THANKS_GROUPS as g (g)}
		<h4 class="thx__group">{t(`about.thx.group.${g}`)}</h4>
		<div class="thx">
			{#each THANKS.filter((x) => x.group === g) as x (x.id)}
				<button type="button" class="thx__card" use:tip={{ text: x.url.replace(/^https:\/\//, ''), side: 'top' }} onclick={() => openExternal(x.url)}>
					<span class="thx__name">{x.name} <ExternalLink size={12} /></span>
					<span class="thx__what">{t(`about.thx.${x.id}`)}</span>
				</button>
			{/each}
		</div>
	{/each}
</AboutBlock>

<style>
	.thx__group {
		margin: 18px 0 10px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 800;
	}

	.thx {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
		gap: 12px;
		padding: 2px 4px 4px 2px;
	}

	.thx__card {
		--tilt: -1.2deg;
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 11px 13px 12px;
		border: 2px solid var(--ui-ink);
		border-radius: 14px;
		background: var(--ui-surface);
		box-shadow: 3px 3px 0 var(--ui-ink);
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;
		transform: rotate(var(--tilt));
		transition:
			transform 0.2s cubic-bezier(0.3, 1.6, 0.5, 1),
			box-shadow 0.15s ease,
			background-color 0.15s ease;
	}

	.thx__card:nth-child(3n + 2) {
		--tilt: 0.9deg;
	}

	.thx__card:nth-child(3n) {
		--tilt: -0.4deg;
	}

	.thx__card:hover {
		background: var(--ui-surface-hover);
		box-shadow: 4px 4px 0 var(--ui-ink);
		transform: rotate(calc(var(--tilt) * -1)) translate(-1px, -1px);
	}

	.thx__card:active {
		box-shadow: 0 0 0 var(--ui-ink);
		transform: translate(2px, 2px);
	}

	:global(:root.ui-straight) .thx__card {
		transform: none;
	}

	.thx__name {
		display: inline-flex;
		gap: 5px;
		align-items: center;
		color: var(--ui-accent);
		font-size: 14px;
		font-weight: 800;
	}

	.thx__what {
		color: var(--ui-text-soft);
		font-size: 12.5px;
		line-height: 1.45;
	}
</style>
