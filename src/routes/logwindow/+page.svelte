<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import TitleBar from '#lib/ui/TitleBar.svelte';
	import InstanceLogs from '#lib/ui/instance/InstanceLogs.svelte';
	import { library } from '#lib/ui/library.svelte.ts';
	import { displayName } from '#lib/ui/home/describe.ts';
	import { APP_NAME } from '#lib/ui/nav.ts';

	const rowId = page.url.searchParams.get('row')?.trim() ?? '';
	const row = $derived(library.rows.find((r) => r.rowId === rowId) ?? null);
	const name = $derived(row ? displayName(row) : '');
	const subtitle = $derived(name ? `${t('logs.windowTitle')} · ${name}` : t('logs.windowTitle'));

	$effect(() => {
		const title = `${subtitle} — ${APP_NAME}`;
		document.title = title;
		if (!isTauriAvailable()) return;
		void import('@tauri-apps/api/window').then(({ getCurrentWindow }) => getCurrentWindow().setTitle(title)).catch(() => {});
	});

	onMount(() => {
		void library.refresh();
		const again = () => {
			if (!document.hidden) void library.refresh();
		};
		document.addEventListener('visibilitychange', again);
		return () => document.removeEventListener('visibilitychange', again);
	});
</script>

<div class="frame">
	<TitleBar {subtitle} />
	<main class="body">
		{#if rowId}
			<InstanceLogs {rowId} popout={false} />
		{/if}
	</main>
</div>

<style>
	.frame {
		display: flex;
		flex-direction: column;
		height: 100vh;
		background: var(--ui-rail);
		color: var(--ui-text);
	}

	.body {
		display: flex;
		flex: 1;
		flex-direction: column;
		min-width: 0;
		min-height: 0;
		margin: 0 12px;
		padding: 16px 18px;
		overflow: hidden;
		border-radius: 14px 14px 0 0;
		background: var(--ui-bg);
		box-shadow: var(--ui-glass);
	}
</style>
