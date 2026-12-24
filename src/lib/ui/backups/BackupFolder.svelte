<script lang="ts">
	import type { Snippet } from 'svelte';
	import { FolderOpen } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke } from '#lib/packages/core-bridge/index.ts';
	import { errorText } from '../home/describe.ts';
	import { tip } from '../tooltip.ts';

	let {
		dir,
		disabled = false,
		onchanged,
		onerror,
		note
	}: { dir: string; disabled?: boolean; onchanged: (dir: string) => void; onerror: (text: string | null) => void; note?: Snippet } = $props();

	async function choose() {
		onerror(null);
		try {
			const next = await invoke<string | null>('instance_backup_choose_dir', { title: t('backups.chooseTitle') });
			if (next) onchanged(next);
		} catch (e) {
			onerror(errorText(e));
		}
	}

	async function reveal() {
		onerror(null);
		try {
			await invoke('instance_backup_reveal');
		} catch (e) {
			onerror(errorText(e));
		}
	}
</script>

<div class="folder">
	<div class="folder__text">
		<span class="folder__dir" use:tip={{ text: dir, side: 'top' }}>{t('backups.where', { dir })}</span>
		{@render note?.()}
	</div>
	<button type="button" class="ui-btn" {disabled} onclick={choose}>{t('backups.changeDir')}</button>
	<button
		type="button"
		class="ui-icon-btn"
		aria-label={t('backups.openDir')}
		use:tip={{ text: t('backups.openDir'), side: 'top' }}
		onclick={reveal}
	>
		<FolderOpen size={16} />
	</button>
</div>

<style>
	.folder {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.folder__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		align-items: flex-start;
		gap: 2px;
		min-width: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.folder__dir {
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
