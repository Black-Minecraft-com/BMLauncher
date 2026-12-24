<script lang="ts">
	import { i18n, t } from '#lib/i18n/index.svelte.ts';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import { onMount } from 'svelte';
	import Modal from './Modal.svelte';
	import PixelSays from './PixelSays.svelte';
	import { launcherUpdate } from './launcherUpdate.svelte.ts';

	type WhatsNew = { build: string; changes: Record<string, string[]> };

	let news = $state<WhatsNew | null>(null);
	const items = $derived(news ? (news.changes[i18n.locale] ?? news.changes.en ?? news.changes.ru ?? []) : []);

	onMount(() => {
		if (!isTauriAvailable()) return;
		let alive = true;
		invoke<WhatsNew | null>('whats_new_pending')
			.then((r) => alive && (news = r && Object.keys(r.changes).length > 0 ? r : null))
			.catch(() => undefined);
		return () => {
			alive = false;
		};
	});

	function close() {
		const n = news;
		news = null;
		if (n) void invoke('whats_new_dismiss', { build: n.build }).catch(() => undefined);
	}
</script>

{#if news && items.length > 0 && !launcherUpdate.popup}
	<Modal title={t('whatsNew.title')} onclose={close} wide>
		<PixelSays>{t('whatsNew.intro')}</PixelSays>
		<div class="scroll">
			<ul class="section__list">
				{#each items as item (item)}<li>{item}</li>{/each}
			</ul>
		</div>
		{#snippet actions()}
			<button type="button" class="ui-btn ui-btn--accent" onclick={close}>{t('whatsNew.ok')}</button>
		{/snippet}
	</Modal>
{/if}

<style>
	.scroll {
		display: flex;
		flex-direction: column;
		gap: 14px;
		max-height: min(50vh, 480px);
		overflow-y: auto;
	}

	.section__list {
		display: flex;
		flex-direction: column;
		gap: 4px;
		margin: 0;
		padding-left: 1.2em;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}
</style>
