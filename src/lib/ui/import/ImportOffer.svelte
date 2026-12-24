<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { onMount } from 'svelte';
	import { slide } from 'svelte/transition';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import ImportDialog from './ImportDialog.svelte';
	import { dismissImportOffer, importOfferCount, launcherImport } from './launcherImport.svelte.ts';

	let count = $state(0);
	let open = $state(false);

	function finish() {
		count = 0;
		void dismissImportOffer();
	}

	$effect(() => {
		if (count > 0 && launcherImport.moved) finish();
	});

	onMount(() => {
		void importOfferCount().then((n) => (count = n));
	});
</script>

{#if count > 0}
	<div class="offer" transition:slide={{ duration: 180 }}>
		<PixelSays>
			<div class="offer__row">
			<p class="offer__text">{t('import.offer.text', { count })}</p>
			<div class="offer__actions">
				<button type="button" class="ui-btn ui-btn--accent" onclick={() => (open = true)}>{t('import.offer.look')}</button>
				<button type="button" class="ui-btn" onclick={finish}>{t('import.offer.skip')}</button>
			</div>
			</div>
		</PixelSays>
	</div>
{/if}

{#if open}
	<ImportDialog onclose={() => (open = false)} />
{/if}

<style>
	.offer__row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px 16px;
	}

	.offer__text {
		flex: 1 1 320px;
		margin: 0;
	}

	.offer__actions {
		display: flex;
		flex-shrink: 0;
		gap: 8px;
	}
</style>
