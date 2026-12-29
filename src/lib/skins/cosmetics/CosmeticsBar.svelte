<script lang="ts">
	import { CircleQuestionMark, Eye } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import HoverCard from '#lib/ui/HoverCard.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { wardrobe } from './wardrobe.svelte.ts';
</script>

<div class="bar">
	<div class="bar__main" use:tip={{ text: t('cosmetics.enabledHint'), side: 'bottom' }}>
		<Switch checked={wardrobe.enabled} onchange={(on) => wardrobe.set('enabled', on)}>{t('cosmetics.enabled')}</Switch>
	</div>
	<HoverCard label={t('cosmetics.who')}>
		{#snippet icon()}<Eye size={18} />{/snippet}
		<Switch checked={wardrobe.showMine} disabled={!wardrobe.enabled} onchange={(on) => wardrobe.set('showMine', on)}>{t('cosmetics.showMine')}</Switch>
		<Switch checked={wardrobe.showOthers} disabled={!wardrobe.enabled} onchange={(on) => wardrobe.set('showOthers', on)}>{t('cosmetics.showOthers')}</Switch>
		<Switch checked={wardrobe.hideDrawings} disabled={!wardrobe.enabled || !wardrobe.showOthers} onchange={(on) => wardrobe.set('hideDrawings', on)}>{t('cosmetics.hideDrawings')}</Switch>
	</HoverCard>
	<HoverCard label={t('cosmetics.help')}>
		{#snippet icon()}<CircleQuestionMark size={18} />{/snippet}
		{t('cosmetics.about')}
	</HoverCard>
</div>

<style>
	.bar {
		display: flex;
		align-items: center;
		gap: 8px;
		margin-left: auto;
	}

	.bar__main {
		padding: 0 12px;
		border-radius: 999px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		white-space: nowrap;
	}

	.bar__main :global(.switch) {
		gap: 10px;
		padding: 8px 0;
	}
</style>
