<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import { DEFAULT_SKINS, defaultChoice, type SavedSkin } from '../api.ts';
	import type { SkinsPage } from '../page/skinsPage.svelte.ts';
	import { pseudo } from '../pseudo/pseudo.svelte.ts';
	import SkinCard from '../SkinCard.svelte';
	import { drawing, type Source } from './drawing.svelte.ts';
	import { toPng } from './image.ts';
	import { blankSkin } from './prepare.ts';

	let { page, saved }: { page: SkinsPage; saved: readonly SavedSkin[] } = $props();

	const blank = toPng(blankSkin('classic'));
	const last = $derived(drawing.choosing ? drawing.preview() : null);
	const ready = $derived(DEFAULT_SKINS.map((s) => defaultChoice(s)));

	const own = $derived(pseudo.own(saved));

	$effect(() => {
		if (drawing.choosing) void pseudo.refresh();
	});

	const copyOf = (from: Source) => void drawing.copy(from);

	async function answer(keep: boolean) {
		const kept = await drawing.grant(saved, keep);
		if (kept) page.shelf.keep(kept);
	}
</script>

{#if drawing.choosing}
	<Modal title={t('draw.startTitle')} wide onclose={() => (drawing.choosing = false)}>
		{#if drawing.error && !drawing.wish}<div class="ui-error" role="alert">{drawing.error}</div>{/if}
		<div class="grid">
			{#if last}
				<SkinCard url={last.url} variant={last.variant} name={t('draw.continue')} onpick={() => void drawing.resume()} />
			{/if}
			<SkinCard url={blank} variant="classic" name={t('draw.blank')} onpick={() => void drawing.want(null, t('draw.mine'))} />
		</div>
		{#if saved.length}
			<h3 class="title">{t('skins.saved')}</h3>
			<div class="grid">
				{#each saved as s (s.id)}
					<SkinCard url={s.dataUrl} variant={s.variant} name={s.name} onpick={() => copyOf({ url: s.dataUrl, variant: s.variant, name: s.name })} />
				{/each}
			</div>
		{/if}
		{#if own.length}
			<h3 class="title">{t('pseudo.title')}</h3>
			<div class="grid">
				{#each own as s (s.id)}
					<SkinCard url={s.url} variant={s.variant} name={s.name} onpick={() => copyOf(s)} />
				{/each}
			</div>
		{/if}
		<h3 class="title">{t('skins.defaults')}</h3>
		<div class="grid">
			{#each ready as c (c.key)}
				<SkinCard url={c.url} variant={c.variant} name={c.name} onpick={() => copyOf(c)} />
			{/each}
		</div>
	</Modal>
{/if}

{#if drawing.wish}
	<Modal title={t('draw.lastTitle')} above onclose={() => (drawing.wish = null)}>
		<p class="text">{t('draw.lastText')}</p>
		{#if drawing.error}<div class="ui-error" role="alert">{drawing.error}</div>{/if}
		{#snippet actions()}
			<button type="button" class="ui-btn" disabled={drawing.saving} onclick={() => void answer(false)}>{t('draw.lastDrop')}</button>
			<button type="button" class="ui-btn ui-btn--accent" disabled={drawing.saving} onclick={() => void answer(true)}>{t('draw.lastKeep')}</button>
		{/snippet}
	</Modal>
{/if}

<style>
	.text {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
	}

	.title {
		margin: 16px 0 10px;
		color: var(--ui-text-strong);
		font-size: 15px;
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
		gap: 10px;
		padding: 2px;
	}
</style>
