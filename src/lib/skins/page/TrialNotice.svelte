<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { fly } from 'svelte/transition';
	import { Check, Undo2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { pseudo } from '../pseudo/pseudo.svelte.ts';
	import SkinHead from '../SkinHead.svelte';
	import { skinUi } from '../skinUi.svelte.ts';
	import type { SkinsPage } from './skinsPage.svelte.ts';

	let { page }: { page: SkinsPage } = $props();

	const trial = $derived(page.trial.value);
	const applying = $derived(page.trial.applying);
</script>

{#if trial && page.trial.ready && !pseudo.offline && skinUi.tab !== 'pseudo'}
	<div class="trial" transition:fly={{ y: -4, duration: 160 }}>
		<PixelSays>
			<div class="trial__row">
				<SkinHead url={trial.choice.url} size={32} radius={7} />
				<div class="trial__text">
					<span class="trial__title">{t('skins.trialTitle', { name: trial.choice.name })}</span>
					<span class="trial__hint">{t('skins.trialHint')}</span>
				</div>
			</div>
			<div class="trial__actions">
				<button type="button" class="ui-btn" disabled={applying} onclick={() => page.trial.cancel()} use:tip={{ text: t('skins.trialCancelTip'), side: 'bottom' }}>
					<Undo2 size={15} />
					{t('skins.trialCancel')}
				</button>
				<button type="button" class="ui-btn ui-btn--accent" disabled={applying} onclick={() => void page.trial.apply()} use:tip={{ text: t('skins.trialApplyTip'), side: 'bottom' }}>
					{#if applying}<PixelRunner size={15} />{:else}<Check size={15} />{/if}
					{t('skins.trialApply')}
				</button>
			</div>
		</PixelSays>
	</div>
{/if}

<style>
	.trial {
		width: 100%;
		max-width: 460px;
		margin-top: 12px;
	}

	.trial__row {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.trial__text {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.trial__title {
		overflow: hidden;
		color: var(--ui-text-strong);
		font-weight: 700;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.trial__hint {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.trial__actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		margin-top: 8px;
	}
</style>
