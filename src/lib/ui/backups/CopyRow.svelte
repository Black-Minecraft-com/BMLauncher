<script lang="ts">
	import { ArchiveRestore, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '../tooltip.ts';

	let {
		title,
		meta,
		hint = '',
		restoreHint = '',
		disabled = false,
		onrestore,
		ondelete
	}: {
		title: string;
		meta: string;
		hint?: string;
		restoreHint?: string;
		disabled?: boolean;
		onrestore: () => void;
		ondelete: () => void;
	} = $props();
</script>

<li class="copy ui-glass">
	<span class="copy__text">
		<span class="copy__title">{title}</span>
		<span class="copy__meta" use:tip={{ text: hint, side: 'top' }}>{meta}</span>
	</span>
	<button type="button" class="ui-btn" {disabled} use:tip={{ text: restoreHint, side: 'top' }} onclick={onrestore}>
		<ArchiveRestore size={15} />
		{t('backups.restore')}
	</button>
	<button
		type="button"
		class="ui-icon-btn"
		{disabled}
		aria-label={t('common.delete')}
		use:tip={{ text: t('common.delete'), side: 'top' }}
		onclick={ondelete}
	>
		<Trash2 size={16} />
	</button>
</li>

<style>
	.copy {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 12px;
		border-radius: var(--ui-radius);
	}

	.copy__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		align-items: flex-start;
		gap: 2px;
		min-width: 0;
	}

	.copy__title {
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 600;
		overflow-wrap: anywhere;
	}

	.copy__meta {
		color: var(--ui-text-muted);
		font-size: 12px;
		overflow-wrap: anywhere;
	}
</style>
