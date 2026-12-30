<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openSettings } from './settingsState.svelte.ts';

	let { onleave }: { onleave: () => void } = $props();

	function go() {
		onleave();
		openSettings('game', 'play');
	}
</script>

<button type="button" class="link" onclick={go}>{t('confirm.noWait')}</button>

<style>
	.link {
		margin-top: 10px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--ui-text-muted);
		font: inherit;
		font-size: 12px;
		text-decoration: underline;
		text-underline-offset: 3px;
		cursor: pointer;
	}

	.link:hover {
		color: var(--ui-text-strong);
	}
</style>
