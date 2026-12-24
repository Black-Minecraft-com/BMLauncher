<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import type { JavaRuntimes } from '#lib/ui/settings/javaRuntimes.svelte.ts';

	let { java }: { java: JavaRuntimes } = $props();
</script>

{#if java.removing}
	{@const j = java.removing}
	<ConfirmDelete
		above
		title={t('settings.java.deleteTitle')}
		text={t('settings.java.deleteText', { name: `Java ${j.major} · ${j.vendor}` })}
		onconfirm={() => void java.remove(j.metaKey)}
		onclose={() => (java.removing = null)}
	/>
{/if}
