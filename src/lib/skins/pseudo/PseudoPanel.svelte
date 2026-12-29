<script lang="ts">
	import { fly } from 'svelte/transition';
	import { ChevronDown, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openExternal } from '#lib/ui/externalLink.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { reach } from '../cosmetics/reach.svelte.ts';
	import { drawing } from '../draw/drawing.svelte.ts';
	import NewSkinCard from '../NewSkinCard.svelte';
	import SkinCard from '../SkinCard.svelte';
	import { readFile, savedChoice, skinsApi, type SavedSkin, type SkinsState, type Variant } from '../api.ts';
	import { keptInPlace } from '../skinName.ts';
	import SkinShop from '../page/SkinShop.svelte';
	import type { SkinsPage } from '../page/skinsPage.svelte.ts';
	import { inspect, pseudo } from './pseudo.svelte.ts';

	let { page }: { page: SkinsPage } = $props();

	const trying = $derived(!!page.trial.value);

	let store = $state<SkinsState>({ saved: [], localSelected: null });
	let open = $state(true);
	let fileError = $state<string | null>(null);
	let fileInput = $state<HTMLInputElement | null>(null);

	const arms = $derived([
		{ id: 'classic' as Variant, label: t('skins.armsWide') },
		{ id: 'slim' as Variant, label: t('skins.armsSlim') }
	]);

	$effect(() => {
		if (!pseudo.able) return;
		let alive = true;
		skinsApi
			.state()
			.then((state) => {
				if (alive) store = state;
			})
			.catch(() => undefined);
		return () => (alive = false);
	});

	function wear(url: string, variant: Variant): Promise<void> {
		page.trial.drop();
		return pseudo.set(url, variant);
	}

	async function rename(skin: SavedSkin, name: string) {
		const saved = await page.shelf.rename(skin, name);
		if (!saved) return;
		store = { ...store, saved: keptInPlace(store.saved, saved) };
		drawing.renamed(saved.id, saved.name);
	}

	async function addFiles(files: FileList | File[] | null) {
		const list = files ? Array.from(files) : [];
		const file = list.find((f) => f.type === 'image/png' || f.name.toLowerCase().endsWith('.png'));
		if (!file) {
			if (list.length) fileError = t('skins.badFile');
			return;
		}
		fileError = null;
		try {
			const url = await readFile(file);
			const check = await inspect(url);
			if (!check.ok) {
				fileError = t('pseudo.badSize', { w: check.width, h: check.height });
				return;
			}
			await wear(url, check.variant);
		} catch {
			fileError = t('skins.badFile');
		}
	}

	const failure = $derived(fileError ?? pseudo.error);
</script>

{#if pseudo.able}
	<PixelSays>
		{#if pseudo.ely}
			<p class="text">{t('pseudo.ely')} <button type="button" class="link" onclick={() => openExternal('https://ely.by/')}>ely.by</button></p>
			{#if pseudo.dataUrl}<p class="text">{t(pseudo.shared ? 'pseudo.elyShared' : 'pseudo.elyAlone')}</p>{/if}
		{:else}
			<p class="text">{t(pseudo.shared ? 'pseudo.pixelShared' : 'pseudo.pixel')}</p>
		{/if}
		<p class="text text--muted">{t('pseudo.pixelHd')}{reach.text ? ` ${t('pseudo.pixelMod', { loaders: reach.text })}` : ''}</p>
		{#if pseudo.dataUrl}
			<div class="share">
				<Switch
					checked={pseudo.shared && pseudo.shareable}
					disabled={pseudo.busy || !pseudo.shareable}
					onchange={(v) => void pseudo.share(v)}
					hint={pseudo.shareable ? undefined : t('pseudo.shareTooBig')}
				>
					{t('pseudo.share')}
				</Switch>
			</div>
		{/if}
	</PixelSays>

	{#if failure}
		<div class="ui-error" role="alert" in:fly={{ y: 4, duration: 160 }}>{failure}</div>
	{/if}

	{#if pseudo.dataUrl}
		<section class="now" in:fly={{ y: 4, duration: 160 }}>
			<div class="now__row">
				<span class="now__label">{t('skins.arms')}</span>
				<Segments items={arms} value={pseudo.variant} label={t('skins.arms')} onpick={(v) => void pseudo.setVariant(v)} />
			</div>
			<button type="button" class="ui-btn" disabled={pseudo.busy} onclick={() => void pseudo.clear()} use:tip={{ text: t('pseudo.removeTip'), side: 'bottom' }}>
				<Trash2 size={15} />
				{t('pseudo.remove')}
			</button>
		</section>
	{/if}

	<section class="group">
		<button type="button" class="group__head" aria-expanded={open} onclick={() => (open = !open)}>
			<ChevronDown size={18} class={open ? 'chev' : 'chev chev--closed'} />
			{t('pseudo.choose')}
		</button>
		{#if open}
			<div class="grid" transition:fly={{ y: -6, duration: 160 }}>
				<NewSkinCard
					mine={[...pseudo.own(store.saved).map((o) => ({ ...o, key: o.url })), ...store.saved.map(savedChoice)]}
					busy={pseudo.busy}
					onbrowse={() => fileInput?.click()}
					onfiles={(files) => void addFiles(files)}
				/>
				{#each pseudo.own(store.saved) as own (own.id)}
					{@const { id } = own}
					<SkinCard
						url={own.url}
						variant={own.variant}
						name={own.name}
						selected={!trying && pseudo.dataUrl === own.url}
						busy={pseudo.busy && (!id || pseudo.dataUrl !== own.url)}
						onpick={() => id && void wear(own.url, own.variant)}
						onremove={!id || pseudo.dataUrl === own.url ? undefined : () => void pseudo.forget(id)}
						removeLabel={t('pseudo.forget')}
						ondraw={() => void drawing.copy(own)}
						onrename={id ? (name) => pseudo.rename(id, name) : undefined}
						drawLabel={t('draw.copy')}
					/>
				{/each}
				{#each store.saved as s (s.id)}
					{@const choice = savedChoice(s)}
					<SkinCard
						url={s.dataUrl}
						variant={s.variant}
						name={s.name}
						selected={!trying && pseudo.dataUrl === s.dataUrl}
						busy={pseudo.busy && pseudo.dataUrl !== s.dataUrl}
						onpick={() => void wear(choice.url, choice.variant)}
						ondraw={() => void drawing.copy(choice)}
						onrename={(name) => void rename(s, name)}
						drawLabel={t('draw.copy')}
					/>
				{/each}
			</div>
		{/if}
	</section>

	<SkinShop {page} />

	<input
		bind:this={fileInput}
		class="file"
		type="file"
		accept="image/png"
		onchange={(e) => {
			void addFiles(e.currentTarget.files);
			e.currentTarget.value = '';
		}}
	/>
{/if}

<style>
	.link {
		padding: 0;
		border: 0;
		background: none;
		color: var(--ui-accent);
		font: inherit;
		font-weight: 700;
		cursor: pointer;
	}

	.link:hover {
		text-decoration: underline;
	}

	.text {
		margin: 0;
	}

	.text + .text {
		margin-top: 6px;
	}

	.text--muted {
		color: var(--ui-text-muted);
	}

	.now {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 14px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.share {
		margin-top: 10px;
		padding-top: 8px;
		border-top: 1px dashed color-mix(in srgb, var(--ui-accent) 40%, transparent);
	}

	.now__row {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.now__label {
		color: var(--ui-text-soft);
		font-size: 13px;
		font-weight: 650;
	}

	.group {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.group__head {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		align-self: flex-start;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--ui-text-strong);
		font: inherit;
		font-size: 18px;
		font-weight: 700;
		cursor: pointer;
	}

	.group__head :global(.chev) {
		color: var(--ui-text-muted);
		transition: transform 0.18s ease;
	}

	.group__head :global(.chev--closed) {
		transform: rotate(-90deg);
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
		gap: 12px;
	}

	.file {
		display: none;
	}
</style>
