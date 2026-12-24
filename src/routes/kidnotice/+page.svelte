<script lang="ts">
	import { page } from '$app/state';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { isTauriAvailable } from '#lib/packages/core-bridge/index.ts';

	const why = page.url.searchParams.get('why') ?? 'time';
	const key = why === 'net' ? 'net' : why === 'over' ? 'over' : 'time';

	async function close() {
		if (!isTauriAvailable()) return;
		const { getCurrentWindow } = await import('@tauri-apps/api/window');
		await getCurrentWindow().close();
	}

	function focusOnMount(node: HTMLButtonElement) {
		node.focus();
	}
</script>

<div class="notice" data-tauri-drag-region>
	<img class="pixel" src="/shortcut/pixel.png" alt="" width="128" height="128" data-tauri-drag-region />
	<h1 class="title" data-tauri-drag-region>{t(`kid.notice.${key}Title`)}</h1>
	<p class="text" data-tauri-drag-region>{t(`kid.notice.${key}Text`)}</p>
	<button type="button" class="ui-btn ui-btn--accent ok" use:focusOnMount onclick={close}>{t('kid.notice.ok')}</button>
</div>

<style>
	.notice {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 14px;
		height: 100vh;
		padding: 24px 32px;
		box-sizing: border-box;
		background: var(--ui-rail);
		color: var(--ui-text);
		text-align: center;
		user-select: none;
	}

	.pixel {
		width: 128px;
		height: 128px;
		image-rendering: pixelated;
	}

	.title {
		margin: 0;
		font-size: 22px;
	}

	.text {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 14px;
		line-height: 1.5;
	}

	.ok {
		min-width: 160px;
		justify-content: center;
		font-size: 15px;
	}
</style>
