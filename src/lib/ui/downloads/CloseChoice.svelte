<script lang="ts">
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import Checkbox from '../Checkbox.svelte';
	import Modal from '../Modal.svelte';
	import PixelSays from '../PixelSays.svelte';

	let asking = $state(false);
	let remember = $state(false);

	function stay() {
		asking = false;
		void invoke('launcher_stay').catch(() => undefined);
	}

	function close(tray: boolean) {
		asking = false;
		void invoke('launcher_close_as', { tray, remember }).catch(() => undefined);
	}

	onMount(() => {
		if (!isTauriAvailable()) return;
		let stop: (() => void) | undefined;
		let gone = false;
		void import('@tauri-apps/api/event').then(async ({ listen }) => {
			const off = await listen('close-choice', () => (asking = true));
			if (gone) off();
			else stop = off;
		});
		return () => {
			gone = true;
			stop?.();
		};
	});
</script>

{#if asking}
	<Modal title={t('closing.title')} onclose={stay} above>
		<PixelSays>{t('closing.text')}</PixelSays>
		<Checkbox checked={remember} onchange={(v) => (remember = v)}>{t('closing.remember')}</Checkbox>
		{#snippet actions()}
			<button type="button" class="ui-btn" onclick={() => close(true)}>{t('closing.tray')}</button>
			<button type="button" class="ui-btn ui-btn--accent" onclick={() => close(false)}>{t('closing.quit')}</button>
		{/snippet}
	</Modal>
{/if}
