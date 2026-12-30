<script lang="ts">
	import { Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { LibraryPick } from './LibraryPick.svelte.ts';

	let { pick }: { pick: LibraryPick } = $props();

	const count = $derived(pick.rows.length);
	const full = $derived(count > 0 && count === pick.free.length);
</script>

<div class="bar" role="toolbar" aria-label={t('library.pick.start')}>
	<b class="count">{t('library.pick.count', { n: count })}</b>
	<button type="button" class="ui-btn" disabled={!pick.free.length} onclick={() => (full ? pick.none() : pick.all())}>
		{t(full ? 'library.pick.none' : 'library.pick.all')}
	</button>
	<span class="gap"></span>
	<button type="button" class="ui-btn ui-btn--danger" disabled={!count} onclick={() => void pick.ask()}>
		<Trash2 size={15} /> {t('common.delete')}
	</button>
	<button type="button" class="ui-btn" onclick={() => pick.stop()}>{t('common.cancel')}</button>
</div>

<style>
	.bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 10px;
		padding: 9px 12px;
		border-radius: 12px;
		background: var(--ui-surface);
	}

	.count {
		min-width: 92px;
		color: var(--ui-text-strong);
		font-size: 14px;
	}

	.gap {
		flex: 1;
	}
</style>
