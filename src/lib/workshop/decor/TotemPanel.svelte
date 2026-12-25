<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { skinsApi, type SavedSkin } from '#lib/skins/api.ts';
	import { currentSkin } from '#lib/skins/current.svelte.ts';
	import SkinHead from '#lib/skins/SkinHead.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { LOOKS } from './design.ts';
	import type { DecorStudio } from './studio.svelte.ts';

	let { studio }: { studio: DecorStudio } = $props();

	let saved = $state.raw<SavedSkin[]>([]);

	const looks = $derived(LOOKS.map((id) => ({ id, label: t(`decor.look.${id}`) })));
	const { look, suit } = $derived(studio.work.totem);

	onMount(async () => {
		saved = (await skinsApi.state().catch(() => null))?.saved ?? [];
	});
</script>

<h2>{t('decor.look')}</h2>
<Segments items={looks} value={look} label={t('decor.look')} onpick={(next) => studio.look(next)} />
<p>{t(`decor.look.${look}.about`)}</p>

{#if look !== 'game'}
	<h2>{t('decor.whose')}</h2>
	<div class="heads">
		<button type="button" class="head head--me" class:on={!suit} aria-pressed={!suit} onclick={() => studio.wear(null)}>
			<SkinHead url={currentSkin.url} size={44} />
			<span><b>{t('decor.me')}</b><small>{t('decor.meAbout')}</small></span>
		</button>
		{#each saved as one (one.id)}
			<button type="button" class="head" class:on={suit?.url === one.dataUrl} aria-pressed={suit?.url === one.dataUrl} aria-label={one.name} use:tip={{ text: one.name, side: 'top' }} onclick={() => studio.wear({ url: one.dataUrl, variant: one.variant })}>
				<SkinHead url={one.dataUrl} size={44} />
			</button>
		{/each}
	</div>
	{#if !saved.length}<p>{t('decor.moreSkins')}</p>{/if}
{/if}

<style>
	h2 {
		margin: 0;
		color: var(--ui-text-strong);
		font: 800 15px/1.3 var(--ui-head);
	}

	p {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	.heads {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(58px, 1fr));
		gap: 8px;
	}

	.head {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 12px;
		padding: 7px;
		border: 0;
		border-radius: 12px;
		background: var(--ui-field);
		color: var(--ui-text);
		font: inherit;
		text-align: left;
		cursor: pointer;
	}

	.head--me {
		grid-column: 1 / -1;
		justify-content: flex-start;
	}

	.head:hover {
		background: var(--ui-chip);
	}

	.on {
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	span {
		display: grid;
		gap: 2px;
	}

	b {
		color: var(--ui-text-strong);
		font-size: 14px;
	}

	small {
		color: var(--ui-text-soft);
		font-size: 12px;
		line-height: 1.4;
	}
</style>
