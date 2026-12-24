<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { Compass, Download, FolderInput, Upload } from '@lucide/svelte';
	import { onDestroy } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { Hit } from '#lib/ui/catalog/types.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import HitSearchBox from './HitSearchBox.svelte';
	import type { CreateInstanceFlow } from './CreateInstanceFlow.svelte.ts';

	let {
		flow,
		onpack,
		onmod,
		onbrowse,
		onfile,
		onimport
	}: {
		flow: CreateInstanceFlow;
		onpack: (hit: Hit) => void;
		onmod: (hit: Hit) => void;
		onbrowse: () => void;
		onfile: () => void;
		onimport: () => void;
	} = $props();

	type Find = 'pack' | 'mod';

	let find = $state<Find>('pack');

	const finds = $derived([
		{ id: 'pack' as Find, label: t('nav.modpacks') },
		{ id: 'mod' as Find, label: t('nav.mods') }
	]);

	const cards = $derived([
		{ icon: Download, title: t('create.custom'), hint: t('create.custom.hint'), run: () => flow.toCustom() },
		{ icon: Compass, title: t('create.fromPack'), hint: t('create.fromPack.hint'), run: onbrowse },
		{ icon: Upload, title: t('create.upload'), hint: t('create.upload.hint'), run: onfile },
		{ icon: FolderInput, title: t('create.import'), hint: t('create.import.hint'), run: onimport }
	]);

	onDestroy(() => flow.dispose());
</script>

<div class="start">
	<div class="know">
		<h3 class="head">{t('create.know')}</h3>
		<Segments items={finds} value={find} label={t('create.know')} onpick={(next) => (find = next)} />
	</div>
	{#key find}
		{#if find === 'pack'}
			<HitSearchBox search={flow.search} label={t('create.know')} placeholder={t('create.searchPlaceholder')} onpick={onpack} />
		{:else}
			<HitSearchBox search={flow.modSearch} label={t('create.knowMod')} placeholder={t('create.modPlaceholder')} onpick={onmod} />
		{/if}
	{/key}

	<div class="or"><span>{t('create.or')}</span></div>

	<h3 class="head">{t('create.type')}</h3>
	<div class="cards">
		{#each cards as card (card.title)}
			<button type="button" class="card" onclick={card.run}>
				<span class="card__icon"><card.icon size={20} /></span>
				<span class="card__text">
					<span class="card__title">{card.title}</span>
					<span class="card__hint">{card.hint}</span>
				</span>
			</button>
		{/each}
	</div>
	{#if flow.creating}<div class="busy"><PixelRunner size={14} /> {t('common.loading')}</div>{/if}
	{#if flow.error}<div class="ui-error">{flow.error}</div>{/if}
</div>

<style>
	.busy {
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--ui-text-muted);
		font-size: 13px;
	}

	.start {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.know {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.head {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 700;
	}

	.or {
		display: flex;
		align-items: center;
		gap: 12px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.or::before,
	.or::after {
		content: '';
		flex: 1;
		height: 1px;
		background: var(--ui-field);
	}

	.cards {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.card {
		display: flex;
		align-items: center;
		gap: 14px;
		padding: 12px 14px;
		border: 0;
		border-radius: var(--ui-radius);
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;
		transition: background-color 0.15s ease;
	}

	.card:hover {
		background: var(--ui-surface-hover);
	}

	.card__icon {
		display: grid;
		place-items: center;
		width: 42px;
		height: 42px;
		flex-shrink: 0;
		border-radius: 10px;
		background: var(--ui-surface);
		color: var(--ui-text-soft);
	}

	.card__text {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.card__title {
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 700;
	}

	.card__hint {
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
