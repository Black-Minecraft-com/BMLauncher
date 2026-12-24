<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { untrack } from 'svelte';
	import { Shirt, Upload, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import SkinStage from './SkinStage.svelte';
	import { capeFront, checkSkin, readFile, type Cape, type EditResult, type Variant } from './api';

	let {
		title,
		url: startUrl,
		variant: startVariant,
		name: startName = '',
		capes = [],
		capeId: startCape = null,
		canCape = false,
		capesError = null,
		saving = false,
		error = null,
		onsave,
		onclose
	}: {
		title: string;
		url: string;
		variant: Variant;
		name?: string;
		capes?: Cape[];
		capeId?: string | null;
		canCape?: boolean;
		capesError?: string | null;
		saving?: boolean;
		error?: string | null;
		onsave: (r: EditResult) => void;
		onclose: () => void;
	} = $props();

	let url = $state(untrack(() => startUrl));
	let variant = $state<Variant>(untrack(() => startVariant));
	let capeId = $state<string | null>(untrack(() => startCape));
	let name = $state(untrack(() => startName));
	let changed = $state(false);
	let fileError = $state<string | null>(null);
	let fronts = $state<Record<string, string>>({});
	let input: HTMLInputElement;

	const capeUrl = $derived(capes.find((c) => c.id === capeId)?.dataUrl ?? null);

	$effect(() => {
		for (const c of capes) {
			if (fronts[c.id]) continue;
			void capeFront(c.dataUrl).then((f) => (fronts = { ...fronts, [c.id]: f }));
		}
	});

	async function pick(e: Event) {
		const file = (e.currentTarget as HTMLInputElement).files?.[0];
		(e.currentTarget as HTMLInputElement).value = '';
		if (!file) return;
		fileError = null;
		try {
			const data = await readFile(file);
			const info = await checkSkin(data);
			if (!info.ok) {
				fileError = t('skins.badSize', { w: info.width, h: info.height });
				return;
			}
			url = data;
			variant = info.variant;
			changed = true;
			if (!name) name = file.name.replace(/\.png$/i, '');
		} catch {
			fileError = t('skins.badFile');
		}
	}
</script>

<Modal {title} {onclose} wide>
	<div class="edit">
		<div class="edit__stage">
			<SkinStage skin={url} {variant} cape={capeUrl} lively zoomable hint={t('skins.dragHint')} />
		</div>
		<div class="edit__side">
			<label class="ui-label">
				{t('skins.name')}
				<input class="ui-input" bind:value={name} maxlength="40" placeholder={t('skins.namePlaceholder')} />
			</label>

			<div class="group">
				<span class="group__title">{t('skins.texture')}</span>
				<button type="button" class="ui-btn" onclick={() => input.click()}><Upload size={15} /> {t('skins.replace')}</button>
				<input bind:this={input} type="file" accept="image/png" hidden onchange={pick} />
				{#if fileError}<span class="group__error">{fileError}</span>{/if}
			</div>

			<div class="group">
				<span class="group__title">{t('skins.arms')}</span>
				<div class="tabs" role="radiogroup">
					<button
						type="button"
						role="radio"
						aria-checked={variant === 'classic'}
						class="tab"
						class:tab--on={variant === 'classic'}
						onclick={() => (variant = 'classic')}>{t('skins.armsWide')}</button
					>
					<button
						type="button"
						role="radio"
						aria-checked={variant === 'slim'}
						class="tab"
						class:tab--on={variant === 'slim'}
						onclick={() => (variant = 'slim')}>{t('skins.armsSlim')}</button
					>
				</div>
			</div>

			<div class="group">
				<span class="group__title">{t('skins.cape')}</span>
				{#if canCape && capesError}
					<span class="group__error">{capesError}</span>
				{:else if canCape}
					<div class="capes">
						<button type="button" class="cape" class:cape--on={capeId === null} onclick={() => (capeId = null)}>
							<span class="cape__none"><X size={16} /></span>
							<span class="cape__name">{t('skins.noCape')}</span>
						</button>
						{#each capes as c (c.id)}
							<button type="button" class="cape" class:cape--on={capeId === c.id} onclick={() => (capeId = c.id)}>
								{#if fronts[c.id]}<img class="cape__img" src={fronts[c.id]} alt="" />{:else}<span class="cape__none"></span>{/if}
								<span class="cape__name">{c.alias || t('skins.capeUnnamed')}</span>
							</button>
						{/each}
					</div>
					{#if capes.length === 0}<span class="group__hint">{t('skins.noCapes')}</span>{/if}
				{:else}
					<span class="group__hint">{t('skins.capeNeedsMs')}</span>
				{/if}
			</div>
		</div>
	</div>
	{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}
	{#snippet actions()}
		<button type="button" class="ui-btn" onclick={onclose}><X size={15} /> {t('common.cancel')}</button>
		<button
			type="button"
			class="ui-btn ui-btn--accent"
			disabled={saving}
			onclick={() => onsave({ url, variant, capeId, textureChanged: changed, name: name.trim() })}
		>
			{#if saving}<PixelRunner size={15} />{:else}<Shirt size={15} />{/if}
			{t('skins.tryOn')}
		</button>
	{/snippet}
</Modal>

<style>
	.edit {
		display: grid;
		grid-template-columns: 220px 1fr;
		gap: 18px;
		min-height: 0;
	}

	.edit__stage {
		height: 340px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-field);
	}

	.edit__side {
		display: flex;
		flex-direction: column;
		gap: 14px;
		min-width: 0;
		overflow-y: auto;
		max-height: 340px;
		padding-right: 4px;
	}

	.group {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 7px;
	}

	.group__title {
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
	}

	.group__hint {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.group__error {
		color: var(--ui-danger);
		font-size: 12px;
	}

	.tabs {
		display: inline-flex;
		gap: 4px;
		padding: 3px;
		border-radius: 9px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	.tab {
		padding: 5px 14px;
		border: 0;
		border-radius: 7px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease;
	}

	.tab:hover {
		color: var(--ui-text-strong);
	}

	.tab--on,
	.tab--on:hover {
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-accent);
	}

	.capes {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(72px, 1fr));
		gap: 8px;
		width: 100%;
	}

	.cape {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 5px;
		padding: 8px 4px 6px;
		border: 0;
		border-radius: var(--ui-radius);
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		color: var(--ui-text-soft);
		font: inherit;
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease,
			transform 0.15s ease;
	}

	.cape:hover {
		color: var(--ui-text-strong);
		transform: translateY(-1px);
	}

	.cape--on,
	.cape--on:hover {
		background: color-mix(in srgb, var(--ui-accent) 16%, var(--ui-chip));
		color: var(--ui-accent);
	}

	.cape__img,
	.cape__none {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 64px;
		border-radius: 4px;
		image-rendering: pixelated;
	}

	.cape__none {
		background: rgb(0 0 0 / 0.15);
	}

	.cape__name {
		overflow: hidden;
		max-width: 100%;
		font-size: 11px;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
