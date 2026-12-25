<script lang="ts">
	import { Plus, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import type { SavedText } from './api.ts';
	import { dyed, flatText, lettersOf } from './ink.ts';
	import InkLine from './InkLine.svelte';
	import InkStops from './InkStops.svelte';
	import { INKS } from './presets.ts';
	import type { InkStudio } from './studio.svelte.ts';

	let { studio }: { studio: InkStudio } = $props();

	type Tab = 'colors' | 'ready' | 'mine';

	let tab = $state<Tab>('colors');
	let doomed = $state.raw<SavedText | null>(null);

	const tabs = $derived((['colors', 'ready', 'mine'] as const).map((id) => ({ id, label: t(`ink.tab.${id}`) })));
	const sixteen = $derived(studio.sixteen);

	$effect(() => {
		const text = tab === 'ready' ? INKS.map(({ id }) => t(`ink.ready.${id}`)).join('') : tab === 'mine' ? studio.shelf.map((s) => flatText(s.design.text)).join('') : '';
		if (studio.face && text) void studio.learn(text);
	});
</script>

{#if studio.face}
	{@const { face, learned } = studio}
	<section class="shelf">
		<Segments items={tabs} value={tab} label={t('ink.shelf')} onpick={(next) => (tab = next)} />
		<div class="scroll">
			{#if tab === 'colors'}
				<InkStops {studio} />
			{:else if tab === 'ready'}
				<div class="list">
					{#each INKS as { id, stops } (id)}
						{@const name = t(`ink.ready.${id}`)}
						<button type="button" class="strip" aria-label={name} onclick={() => studio.wear(stops)}>
							<InkLine {face} {learned} chunks={dyed(lettersOf(name), stops, { sixteen })} styles={[]} />
							<i style:background="linear-gradient(90deg, {stops.join(', ')})"></i>
						</button>
					{/each}
				</div>
			{:else}
				<div class="list">
					<button type="button" class="strip strip--new" onclick={() => studio.begin()}><Plus size={18} />{t('ink.begin')}</button>
					{#each studio.shelf as saved (saved.id)}
						{@const { stops, styles } = saved.design}
						{@const text = flatText(saved.design.text)}
						<div class="own">
							<button type="button" class="strip" class:strip--on={saved.id === studio.savedId} aria-label={text} onclick={() => studio.resume(saved)}>
								<InkLine {face} {learned} chunks={dyed(lettersOf(text), stops, { sixteen })} {styles} />
							</button>
							<button type="button" class="bin" aria-label={t('ink.forget')} use:tip={{ text: t('ink.forgetYes'), side: 'top' }} onclick={() => (doomed = saved)}><Trash2 size={14} /></button>
						</div>
					{/each}
				</div>
				{#if studio.shelfReady && !studio.shelf.length}<p class="none">{t('ink.noneSaved')}</p>{/if}
			{/if}
		</div>
	</section>
{/if}

{#if doomed}
	{@const { id } = doomed}
	<ConfirmDelete
		title={t('ink.forget')}
		text={t('ink.forgetText')}
		confirmLabel={t('ink.forgetYes')}
		onclose={() => (doomed = null)}
		onconfirm={() => {
			doomed = null;
			void studio.forget(id);
		}}
	/>
{/if}

<style>
	.shelf {
		display: flex;
		flex-direction: column;
		gap: 13px;
		min-height: 0;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.shelf > :global(.segments > button) {
		flex: 1 0 auto;
		justify-content: center;
		padding-inline: 8px;
	}

	.scroll {
		flex: 1;
		min-height: 0;
		overflow: hidden auto;
		margin: 0 -4px;
		padding: 4px 5px;
	}

	.list {
		display: grid;
		gap: 10px;
	}

	.strip {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 9px;
		width: 100%;
		min-height: 46px;
		box-sizing: border-box;
		overflow: hidden;
		padding: 8px 12px 10px;
		position: relative;
		border: 0;
		border-radius: 11px;
		background: #17131b;
		box-shadow: 0 0 0 2px var(--ui-ink);
		cursor: pointer;
		transition: transform 0.18s cubic-bezier(0.3, 1.6, 0.5, 1);
	}

	.strip i {
		position: absolute;
		inset: auto 0 0;
		height: 5px;
	}

	.strip:hover {
		box-shadow: 0 0 0 2px var(--ui-accent);
		transform: translateY(-2px) rotate(-0.6deg);
	}

	.strip:active {
		transform: scale(0.97);
	}

	.strip--on {
		box-shadow: 0 0 0 2.5px var(--ui-accent);
	}

	.strip--new {
		border: 2px dashed var(--ui-line);
		background: none;
		box-shadow: none;
		color: var(--ui-text);
		font: 700 14px/1.3 inherit;
		font-family: inherit;
	}

	.own {
		position: relative;
	}

	.bin {
		position: absolute;
		top: 50%;
		right: 9px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 27px;
		height: 27px;
		padding: 0;
		border: 0;
		border-radius: 8px;
		background: #3a3040;
		color: #ffffff;
		opacity: 0;
		cursor: pointer;
		transform: translateY(-50%);
	}

	.own:hover .bin,
	.bin:focus-visible {
		opacity: 1;
	}

	.bin:hover {
		background: var(--ui-danger);
	}

	.none {
		margin: 14px 2px 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}

	@media (max-width: 1140px) {
		.shelf {
			padding: 10px;
		}
	}
</style>
