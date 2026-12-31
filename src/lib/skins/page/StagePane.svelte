<script lang="ts">
	import { fly } from 'svelte/transition';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { itemName } from '../cosmetics/catalog.ts';
	import OutfitDock from '../cosmetics/OutfitDock.svelte';
	import SurpriseButton from '../cosmetics/SurpriseButton.svelte';
	import { wardrobe } from '../cosmetics/wardrobe.svelte.ts';
	import SkinStage from '../SkinStage.svelte';
	import { skinUi } from '../skinUi.svelte.ts';
	import CapeNotice from './CapeNotice.svelte';
	import { hiddenAccounts } from '#lib/ui/accounts/hiddenAccounts.svelte.ts';
	import type { SkinsPage } from './skinsPage.svelte.ts';
	import StageActions from './StageActions.svelte';
	import TrialNotice from './TrialNotice.svelte';

	let { page }: { page: SkinsPage } = $props();

	const tab = $derived(skinUi.tab);
	const controls = $derived(page.controls);
	const stage = $derived(page.stage);
</script>

<section class="stage">
	<div class="stage__head">
		<h1 class="stage__title">{t('skins.title')}</h1>
		{#if tab === 'cosmetics'}<SurpriseButton />{/if}
	</div>
	<div class="stage__name" class:nick={!!(page.shelf.profile?.name ?? page.shelf.account?.name)}>{hiddenAccounts.shown(page.shelf.displayName)}</div>
	{#if tab === 'cosmetics' && wardrobe.worn.length}
		<p class="stage__worn" transition:fly={{ y: -4, duration: 160 }}>{wardrobe.worn.map(itemName).join(' · ')}</p>
	{/if}
	<div class="stage__view">
		<SkinStage bind:this={controls.stage} skin={stage.skin} variant={stage.variant} cape={stage.cape} outfit={wardrobe.visible} pullable={tab === 'capes'} zoomable roams remember={skinUi.view} onshy={() => (controls.partying = false)} hint={t('skins.dragHint')} />
	</div>
	{#if tab === 'cosmetics'}
		<OutfitDock url={page.stageUrl} variant={stage.variant} />
	{/if}
	<div class="stage__foot">
		<TrialNotice {page} />
		<CapeNotice {page} />
		{#if controls.partying}
			<label class="tempo" transition:fly={{ y: -4, duration: 160 }}>
				<span>{t('skins.tempo')}</span>
				<input type="range" min="0.6" max="1.6" step="0.05" value={controls.tempo} oninput={(e) => controls.setTempo(Number(e.currentTarget.value))} />
				<span class="tempo__value">{controls.tempo.toFixed(2)}×</span>
			</label>
		{/if}
		<StageActions {page} />
	</div>
</section>

<style>
	.stage {
		display: flex;
		flex-direction: column;
		align-items: center;
		overflow: hidden auto;
		box-sizing: border-box;
		min-height: 0;
		margin: -12px 0 0 -12px;
		padding: 12px 12px 0;
		width: clamp(300px, 42%, 680px);
		flex-shrink: 0;
	}

	.stage__head {
		position: relative;
		z-index: 2;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		width: 100%;
		margin-bottom: 8px;
	}

	.stage__title {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 22px;
		font-weight: 700;
	}

	.stage__name {
		padding: 4px 12px;
		border-radius: 8px;
		background: rgb(0 0 0 / 0.35);
		color: #fff;
		font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace;
		font-size: 20px;
		letter-spacing: 0.04em;
	}

	.stage__worn {
		max-width: 100%;
		margin: 8px 0 0;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 650;
		line-height: 1.35;
		text-align: center;
		text-wrap: balance;
	}

	.stage__view {
		display: flex;
		flex: 1;
		width: 100%;
		min-height: 340px;
	}

	.stage__foot {
		position: sticky;
		bottom: 0;
		z-index: 3;
		display: flex;
		flex-direction: column;
		align-items: center;
		flex-shrink: 0;
		width: 100%;
		background: var(--ui-bg);
		container-type: inline-size;
	}

	@container (max-width: 340px) {
		.stage__foot :global(.pixel) {
			margin-inline: 2px 5px;
			padding: 8px 10px;
		}

		.stage__foot :global(.pixel__face) {
			display: none;
		}

		.stage__foot :global(.trial) {
			margin-top: 6px;
		}

		.stage__foot :global(.trial__title) {
			display: -webkit-box;
			-webkit-box-orient: vertical;
			-webkit-line-clamp: 2;
			line-clamp: 2;
			line-height: 1.3;
			white-space: normal;
		}

		.stage__foot :global(.trial__hint) {
			display: none;
		}

		.stage__foot :global(.trial__actions) {
			flex-wrap: wrap;
			gap: 6px;
		}

		.stage__foot :global(.trial__actions .ui-btn) {
			flex: 1 1 auto;
			justify-content: center;
			gap: 5px;
			padding: 7px 6px;
			font-size: 12px;
			white-space: nowrap;
		}
	}

	.tempo {
		display: flex;
		align-items: center;
		gap: 8px;
		margin-top: 10px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.tempo input {
		width: 150px;
		accent-color: var(--ui-accent);
	}

	.tempo__value {
		min-width: 40px;
		color: var(--ui-text-strong);
		font-variant-numeric: tabular-nums;
	}

	@media (max-height: 820px) {
		.stage__view {
			min-height: 160px;
		}
	}

	@media (max-width: 900px) {
		.stage {
			width: 240px;
		}
	}
</style>
