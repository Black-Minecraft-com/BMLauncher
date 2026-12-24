<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
		import PixelSays from '../PixelSays.svelte';
	import { loaderName, type ContentUpdates, type LoaderNeed } from './contentUpdates.svelte';

	let { store, titles, need, game }: { store: ContentUpdates; titles: string[]; need: LoaderNeed; game: string } = $props();
</script>

<PixelSays>
	<p class="text">
		{t('updates.pixel.loaderNeeded', {
			names: titles.join(', '),
			loader: loaderName(need.loader),
			required: need.required,
			installed: need.installed ?? '?',
			game
		})}
	</p>
	<button type="button" class="ui-btn ui-btn--accent" disabled={store.busy} onclick={() => store.upgradeLoader()}>
		{#if store.upgradingLoader}<PixelRunner size={14} /> {t('updates.loaderUpgrading')}{:else}{t('updates.loaderUpgrade')}{/if}
	</button>
</PixelSays>

<style>
	.text {
		margin: 0 0 8px;
	}
</style>
