<script lang="ts">
	import { Copy, FolderOpen, Lock, LockOpen } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Menu from '#lib/ui/Menu.svelte';
	import type { ContentModel } from './ContentModel.svelte.ts';
	import type { ContentRow } from './contentRow.ts';

	let { model, row }: { model: ContentModel; row: ContentRow } = $props();
</script>

<Menu label={t('content.row.menu', { name: row.name })}>
	{#snippet children(close)}
		<button type="button" class="menu-item" onclick={() => (close(), model.reveal(row))}>
			<FolderOpen size={15} /> {t('content.row.showFile')}
		</button>
		{#if row.link}
			<button type="button" class="menu-item" onclick={() => (close(), model.copyLink(row))}>
				<Copy size={15} /> {t('content.row.copyLink')}
			</button>
		{/if}
		{#if row.projectId}
			<div class="menu-sep"></div>
			<button type="button" class="menu-item" onclick={() => (close(), model.freeze(row, !row.frozen))}>
				{#if row.frozen}<LockOpen size={15} /> {t('content.row.unfreeze')}{:else}<Lock size={15} /> {t('content.row.freeze')}{/if}
			</button>
		{/if}
	{/snippet}
</Menu>
