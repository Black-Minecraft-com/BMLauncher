<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';
	import { downloads } from './downloads.svelte.ts';

	const FRAGILE = ['backup', 'export', 'import'];
	const fragile = $derived(downloads.running.some((j) => FRAGILE.includes(j.kind)));

	function stay() {
		downloads.closing = false;
		void invoke('launcher_stay').catch(() => undefined);
	}

	function leave(finish: boolean) {
		downloads.closing = false;
		void invoke('launcher_leave', { finish }).catch(() => undefined);
	}

	onMount(() => {
		if (!isTauriAvailable()) return;
		let stop: (() => void) | undefined;
		let gone = false;
		void import('@tauri-apps/api/event').then(async ({ listen }) => {
			const off = await listen('close-asked', () => (downloads.closing = true));
			if (gone) off();
			else stop = off;
		});
		return () => {
			gone = true;
			stop?.();
		};
	});
</script>

{#if downloads.closing}
	<Modal title={t('crate.close.title')} onclose={stay} above wide>
		<PixelSays>{t(fragile ? 'crate.close.fragile' : 'crate.close.text')}</PixelSays>
		{#snippet actions()}
			<button type="button" class="ui-btn" onclick={stay}>{t('crate.close.stay')}</button>
			<button type="button" class="ui-btn" onclick={() => leave(false)}>{t('crate.close.now')}</button>
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => leave(true)}>{t('crate.close.finish')}</button>
		{/snippet}
	</Modal>
{/if}
