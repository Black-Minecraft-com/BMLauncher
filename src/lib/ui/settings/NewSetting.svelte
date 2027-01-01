<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { settingsNews } from './SettingsNews.svelte.ts';

	let { tab, section }: { tab: string; section: string } = $props();

	function track(node: HTMLElement) {
		let viewed = false;
		const observer = new IntersectionObserver(([entry]) => {
			if (entry.isIntersecting) viewed = true;
		});
		observer.observe(node);
		return {
			destroy() {
				observer.disconnect();
				if (viewed) settingsNews.read(tab, section);
			}
		};
	}
</script>

{#if settingsNews.hint(tab, section)}
	<span use:track>{t('settings.fresh')}</span>
{/if}

<style>
	span {
		display: inline-block;
		margin-inline-start: 6px;
		padding: 3px 7px;
		border-radius: 6px;
		background: var(--ui-accent);
		color: var(--ui-on-accent);
		font-size: 11px;
		font-weight: 750;
		rotate: -2deg;
	}
</style>
