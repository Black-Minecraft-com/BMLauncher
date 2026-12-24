<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import type { SkinsPage } from '../page/skinsPage.svelte.ts';
	import SkinGroup from '../page/SkinGroup.svelte';
	import { drawing } from '../draw/drawing.svelte.ts';
	import SkinCard from '../SkinCard.svelte';
	import { skinUi } from '../skinUi.svelte.ts';
	import KindTabs from './KindTabs.svelte';
	import { popular, popularChoice } from './popular.svelte.ts';

	let { page }: { page: SkinsPage } = $props();

	const STEP = 40;

	const trial = $derived(page.trial);
	let more = $state({ kind: popular.kind, count: STEP });
	const count = $derived(more.kind === popular.kind ? more.count : STEP);
	const cards = $derived(popular.shown.slice(0, count));

	$effect(() => void popular.load());

	function grow(node: HTMLElement) {
		const watch = new IntersectionObserver(
			(seen) => {
				if (seen.some((x) => x.isIntersecting)) more = { kind: popular.kind, count: count + STEP };
			},
			{ rootMargin: '500px' }
		);
		watch.observe(node);
		return { destroy: () => watch.disconnect() };
	}
</script>

<SkinGroup title={t('skins.popular.title')} bind:open={skinUi.showOthers} plain>
	{#if popular.failed}
		<PixelSays>
			<p class="text">{t('skins.popular.failed')}</p>
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => void popular.load()}>{t('common.retry')}</button>
		</PixelSays>
	{:else if popular.skins.length}
		<KindTabs />
		<div class="grid">
			{#each cards as skin (skin.id)}
				{@const choice = popularChoice(skin)}
				<SkinCard
					url={choice.url}
					variant={choice.variant}
					name={choice.name}
					bare
					selected={trial.shownKey === choice.key}
					busy={trial.applying && trial.shownKey === choice.key}
					onpick={() => trial.pick(choice)}
					ondraw={() => void drawing.copy(choice)}
					drawLabel={t('draw.copy')}
				/>
			{/each}
		</div>
		{#if cards.length < popular.shown.length}
			{#key `${popular.kind}:${cards.length}`}<div class="more" use:grow></div>{/key}
		{/if}
	{:else}
		<div class="grid" aria-busy="true">
			{#each { length: 12 } as _, i (i)}<div class="blank"></div>{/each}
		</div>
	{/if}
</SkinGroup>

<style>
	.text {
		margin: 0 0 8px;
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
		gap: 12px;
	}

	@media (max-width: 1100px) {
		.grid {
			grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
			gap: 10px;
		}
	}

	.blank {
		aspect-ratio: 5 / 7;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		opacity: 0.6;
	}

	.more {
		height: 1px;
	}
</style>
