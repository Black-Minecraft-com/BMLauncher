<script lang="ts">
	import { Palette, RefreshCw, Upload } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { toIconPng } from '#lib/ui/shortcut/iconImage.ts';
	import type { Snippet } from 'svelte';
	import type { IconComposer } from './IconComposer.svelte.ts';
	import IconPreview from './IconPreview.svelte';

	let {
		composer,
		current = null,
		disabled = false,
		oncustomize,
		onchange,
		head,
		children
	}: {
		composer: IconComposer;
		current?: string | null;
		disabled?: boolean;
		oncustomize: () => void;
		onchange?: () => void;
		head?: Snippet;
		children?: Snippet;
	} = $props();

	const MAX_FILE_BYTES = 20 * 1024 * 1024;

	let fileInput = $state<HTMLInputElement | null>(null);
	let error = $state<string | null>(null);

	const shown = $derived(composer.uploaded ?? (composer.choice ? null : current));

	async function onFile(e: Event & { currentTarget: HTMLInputElement }) {
		const file = e.currentTarget.files?.[0];
		e.currentTarget.value = '';
		if (!file) return;
		error = null;
		if (file.size > MAX_FILE_BYTES) {
			error = t('shortcut.iconTooBig');
			return;
		}
		const url = URL.createObjectURL(file);
		try {
			composer.useUploaded(await toIconPng(url, false));
		} catch {
			error = t('shortcut.iconBad');
			return;
		} finally {
			URL.revokeObjectURL(url);
		}
		onchange?.();
	}

	function randomize() {
		composer.randomize();
		onchange?.();
	}
</script>

<div class="icon" class:icon--head={!!head}>
	<IconPreview
		manifest={composer.manifest}
		background={composer.choice?.background ?? null}
		symbol={composer.choice?.symbol ?? null}
		uploaded={shown}
		size={96}
	/>
	<div class="icon__side">
		{#if head}{@render head()}{/if}
		<div class="icon__btns">
			<button type="button" class="ui-btn" {disabled} onclick={() => fileInput?.click()}><Upload size={15} /> {t('create.icon.upload')}</button>
			<button type="button" class="ui-btn" disabled={disabled || !composer.ready} onclick={randomize}>
				<RefreshCw size={15} /> {t('icon.randomize')}
			</button>
			<button type="button" class="ui-btn" disabled={disabled || !composer.ready} onclick={oncustomize}>
				<Palette size={15} /> {t('create.icon.customize')}
			</button>
		</div>
		{#if children}{@render children()}{/if}
	</div>
	<input class="file" type="file" accept="image/*" bind:this={fileInput} onchange={onFile} tabindex="-1" aria-hidden="true" />
</div>
{#if error}<div class="ui-error">{error}</div>{/if}

<style>
	.icon {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.icon--head {
		align-items: flex-start;
		gap: 16px;
	}

	.icon__side {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
		min-width: 0;
	}

	.icon--head .icon__side {
		flex: 1;
		align-items: stretch;
	}

	.icon__btns {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 6px;
	}

	.icon--head .icon__btns {
		flex-direction: row;
		flex-wrap: wrap;
	}

	.file {
		display: none;
	}
</style>
