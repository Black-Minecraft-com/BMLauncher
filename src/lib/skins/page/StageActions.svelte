<script lang="ts">
	import { Feather, Music, Pause, Paintbrush, Play, Square, WavesHorizontal } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { skinUi } from '../skinUi.svelte.ts';
	import CapeArt from './CapeArt.svelte';
	import LightMenu from './LightMenu.svelte';
	import { drawing } from '../draw/drawing.svelte.ts';
	import { fitsOneRow } from './rowFit.ts';
	import type { SkinsPage } from './skinsPage.svelte.ts';

	let { page }: { page: SkinsPage } = $props();

	const controls = $derived(page.controls);
	const partying = $derived(controls.partying);
	const doing = $derived(controls.doing);
	const frozen = $derived(controls.frozen);

	let row = $state<HTMLElement>();
	let moves = $state<HTMLElement>();
	let view = $state<HTMLElement>();
	let stacked = $state(false);

	const widths = (group: HTMLElement) => [...group.children].map((x) => (x as HTMLElement).offsetWidth);

	$effect(() => {
		if (!row || !moves || !view) return;
		const [space, left, right] = [row, moves, view];
		const measure = () => (stacked = !fitsOneRow(space.clientWidth, widths(left), widths(right)));
		const watch = new ResizeObserver(measure);
		[space, left, right].forEach((x) => watch.observe(x));
		measure();
		return () => watch.disconnect();
	});

	const iconTip = (text: string) => ({ text, side: 'top' as const });
</script>

<div class="stage__actions" class:stage__actions--stacked={stacked} bind:this={row}>
	<div class="stage__group" bind:this={moves}>
		<button type="button" class="ui-btn" class:ui-btn--accent={partying} aria-label={partying ? t('skins.stopDance') : t('skins.dance')} onclick={() => controls.toggleParty()} use:tip={iconTip(partying ? t('skins.stopDance') : t('skins.dance'))}>
			{#if partying}<Square size={14} />{:else}<Music size={15} />{/if}
			<span class="lbl">{partying ? t('skins.stopDance') : t('skins.dance')}</span>
		</button>
		<button type="button" class="ui-btn" class:ui-btn--accent={doing === 'swim'} aria-label={doing === 'swim' ? t('skins.stopDance') : t('skins.swim')} onclick={() => controls.toggleActivity('swim')} use:tip={iconTip(doing === 'swim' ? t('skins.stopDance') : t('skins.swim'))}>
			{#if doing === 'swim'}<Square size={14} />{:else}<WavesHorizontal size={15} />{/if}
			<span class="lbl">{doing === 'swim' ? t('skins.stopDance') : t('skins.swim')}</span>
		</button>
		<button type="button" class="ui-btn" class:ui-btn--accent={doing === 'fly'} aria-label={doing === 'fly' ? t('skins.stopDance') : t('skins.fly')} onclick={() => controls.toggleActivity('fly')} use:tip={iconTip(doing === 'fly' ? t('skins.stopDance') : t('skins.fly'))}>
			{#if doing === 'fly'}<Square size={14} />{:else}<Feather size={15} />{/if}
			<span class="lbl">{doing === 'fly' ? t('skins.stopDance') : t('skins.fly')}</span>
		</button>
		<button type="button" class="ui-btn" class:ui-btn--accent={frozen} aria-label={frozen ? t('skins.unfreeze') : t('skins.freeze')} aria-pressed={frozen} onclick={() => controls.toggleFreeze()} use:tip={iconTip(frozen ? t('skins.unfreeze') : t('skins.freeze'))}>
			{#if frozen}<Play size={15} />{:else}<Pause size={15} />{/if}
			<span class="lbl">{frozen ? t('skins.unfreeze') : t('skins.freeze')}</span>
		</button>
	</div>
	<div class="stage__group stage__group--view" bind:this={view}>
		<button type="button" class="ui-btn stage__draw" aria-label={t('skins.edit')} disabled={page.trial.applying} onclick={() => void drawing.copy({ url: page.stageUrl, variant: page.stage.variant, name: page.stageName })} use:tip={iconTip(t('skins.edit'))}><Paintbrush size={15} /></button>
		<LightMenu />
		{#if page.shelf.msUuid && skinUi.tab !== 'pseudo'}
			<button type="button" class="ui-btn stage__cape" aria-label={t('skins.cape')} disabled={page.shelf.loading || !page.trial.shown || page.trial.applying} onclick={() => page.editor.start()} use:tip={iconTip(t('skins.cape'))}>
				<CapeArt url={page.trial.shownCape?.dataUrl ?? null} width={11} height={17} />
				<span>{t('skins.cape')}</span>
			</button>
		{/if}
	</div>
</div>

<style>
	.stage__actions .lbl {
		display: none;
	}

	.stage__actions {
		position: relative;
		box-sizing: border-box;
		padding: 6px 0;
		width: 100%;
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		align-items: center;
		gap: 8px 14px;
		margin-top: 4px;
	}

	.stage__group {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 8px;
	}

	.stage__group--view {
		padding-left: 14px;
		border-left: 1px solid var(--ui-border, rgb(127 127 127 / 0.18));
	}

	.stage__actions--stacked {
		flex-direction: column;
		flex-wrap: nowrap;
	}

	.stage__actions--stacked .stage__group--view {
		padding-left: 0;
		border-left: 0;
	}
</style>
