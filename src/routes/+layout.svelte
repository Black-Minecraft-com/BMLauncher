<script lang="ts">
	import '@fontsource/onest/400.css';
	import '@fontsource/onest/500.css';
	import '@fontsource/onest/600.css';
	import '@fontsource/onest/700.css';
	import '@fontsource/m-plus-rounded-1c/latin-800.css';
	import '@fontsource/m-plus-rounded-1c/latin-ext-800.css';
	import '@fontsource/m-plus-rounded-1c/cyrillic-800.css';
	import '@fontsource/m-plus-rounded-1c/cyrillic-ext-800.css';
	import '@fontsource/m-plus-rounded-1c/vietnamese-800.css';
	import '../app.css';
	import '#lib/ui/theme.css';
	import { backdrop } from '#lib/ui/backdrop.svelte.ts';
	import { onMount, type Snippet } from 'svelte';
	import { fade } from 'svelte/transition';
	import { page } from '$app/state';
	import { isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import BackdropLayer from '#lib/ui/BackdropLayer.svelte';
	import TitleBar from '#lib/ui/TitleBar.svelte';
	import Sidebar from '#lib/ui/Sidebar.svelte';
	import LaunchNotice from '#lib/ui/LaunchNotice.svelte';
	import TroubleHost from '#lib/ui/trouble/TroubleHost.svelte';
	import { javaSwaps } from '#lib/ui/javaSwap.svelte.ts';
	import { trouble } from '#lib/ui/trouble/trouble.svelte.ts';
	import LaunchAsks from '#lib/ui/LaunchAsks.svelte';
	import { startShortcutLaunches } from '#lib/ui/shortcut/shortcutLaunch.svelte.ts';
	import { music } from '#lib/music/music.svelte.ts';
	import { windowAway } from '#lib/ui/windowAway.svelte.ts';
	import { startDeepLinks } from '#lib/ui/deepLink.svelte.ts';
	import DeepLinkHost from '#lib/ui/DeepLinkHost.svelte';
	import WorldCallHost from '#lib/ui/worldcall/WorldCallHost.svelte';
	import CreateInstanceHost from '#lib/ui/create/CreateInstanceHost.svelte';
	import { BootSplash } from '#lib/ui/bootSplash.svelte.ts';
	import SettingsDialog from '#lib/ui/SettingsDialog.svelte';
	import InstanceSettingsHost from '#lib/ui/instance/InstanceSettingsHost.svelte';
	import WhatsNew from '#lib/ui/WhatsNew.svelte';
	import LauncherUpdate from '#lib/ui/LauncherUpdate.svelte';
	import UpdateToast from '#lib/ui/UpdateToast.svelte';
	import ExternalLinkDialog from '#lib/ui/ExternalLinkDialog.svelte';
	import { settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import { APP_NAME } from '#lib/ui/nav.ts';
	import { applyFur, applyPalette, applyStraight, applyTheme, readFur, readPalette, readStraight, readTheme, watchSystemTheme } from '#lib/ui/theme.ts';
	import { tellLauncherLang } from '#lib/ui/settings/newLook.svelte.ts';
	import { watchPads } from '#lib/ui/gamepadNav.ts';
	import { padMode } from '#lib/ui/padMode.svelte.ts';
	import PadKeyboard from '#lib/ui/PadKeyboard.svelte';
	import { t, intlTag } from '#lib/i18n/index.svelte.ts';
	import { trayBridge } from '#lib/ui/tray.svelte.ts';
	import { macMenu } from '#lib/ui/macMenu.svelte.ts';
	import { discordPresenceTexts } from '#lib/ui/discordPresence.svelte.ts';
	import { logUi, logUiClicks, logUiErrors, readable } from '#lib/ui/uiLog.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import { startRedirectTarget } from '#lib/ui/startPage.svelte.ts';
	import ParentGate from '#lib/ui/ParentGate.svelte';
	import { parentGate } from '#lib/ui/parentGate.svelte.ts';

	let { children }: { children: Snippet } = $props();

	const bare = page.url.pathname.startsWith('/logwindow') || page.url.pathname.startsWith('/kidnotice');

	function blockBrowserMenu(e: MouseEvent) {
		const el = e.target as HTMLElement | null;
		if (el?.closest('input, textarea, [contenteditable="true"]')) return;
		e.preventDefault();
	}

	function blockAutoscroll(e: MouseEvent) {
		if (e.button !== 1 || !page.url.pathname.startsWith('/skins')) return;
		const el = e.target as HTMLElement | null;
		if (el?.closest('input, textarea, [contenteditable="true"]')) return;
		e.preventDefault();
	}

	$effect(() => {
		if (!bare) trayBridge.sync();
	});
	$effect(() => {
		if (!bare) macMenu.sync();
	});
	$effect(() => {
		if (!bare) discordPresenceTexts.sync();
	});
	$effect(() => {
		const at = readable(page.url);
		if (!bare) logUi(`Страница: ${at}`);
	});

	$effect(() => {
		if (!bare) tellLauncherLang();
	});

	const gamepad = $derived(padMode.family);
	let padInput = $state<HTMLInputElement>();

	onMount(() => {
		applyTheme(readTheme(), false);
		applyFur(readFur(), false);
		applyPalette(readPalette(), false);
		applyStraight(readStraight(), false);
		document.documentElement.lang = intlTag();
		const stopTheme = watchSystemTheme();
		if (!import.meta.env.DEV) document.addEventListener('contextmenu', blockBrowserMenu);
		document.addEventListener('mousedown', blockAutoscroll);

		if (!isTauriAvailable()) {
			new BootSplash(document).finish();
			return stopTheme;
		}
		const stopErrorLog = logUiErrors();
		if (bare) {
			return () => {
				stopTheme();
				stopErrorLog();
			};
		}
		const stopSplash = new BootSplash(document).start();
		const stopClicks = logUiClicks(() => readable(page.url));
		parentGate.start();
		const stopAway = windowAway.start();
		const stopPads = watchPads(kind => padMode.family = kind, input => padInput = input);
		const stopMusic = music.start();
		if (page.url.pathname === '/' && !page.url.search) {
			const target = startRedirectTarget();
			if (target) void navigateApp(target);
		}
		void backdrop.load();
		trayBridge.start();
		trouble.start();
		javaSwaps.start();
		startShortcutLaunches();
		startDeepLinks();
		return () => {
			stopSplash();
			stopAway();
			stopPads?.();
			stopMusic();
			stopTheme();
			stopErrorLog();
			stopClicks();
		};
	});
</script>

<svelte:head>
	<title>{APP_NAME}</title>
</svelte:head>

{#if bare}
	{@render children()}
	<ExternalLinkDialog />
{:else}
<div
	class="frame"
	class:frame--picture={!!backdrop.url}
>
	<BackdropLayer />
	<TitleBar friends />
	<div class="frame__stage">
	<div class="frame__body" inert={settingsDialog.open || parentGate.locked || !!trouble.shown}>
		<Sidebar />
		<div class="frame__main">
			{#key page.url.pathname}
				<main class="frame__page" in:fade={{ duration: 120 }}>
					{@render children()}
				</main>
			{/key}
			<div class="frame__asks"><LaunchAsks /></div>
			<LaunchNotice />
		</div>
	</div>
	{#if parentGate.locked}
		<ParentGate />
	{/if}
	</div>
	{#if !parentGate.locked}
		{#if settingsDialog.open}
			<SettingsDialog />
		{/if}
		<InstanceSettingsHost />
		<WhatsNew />
		<LauncherUpdate />
		<UpdateToast />
		<TroubleHost />
	{/if}
	<ExternalLinkDialog />
	<DeepLinkHost />
	<WorldCallHost />
	<CreateInstanceHost />
	{#if padInput}
		<PadKeyboard input={padInput} onclose={() => padInput = undefined} />
	{:else if gamepad}
		<div class="pad-help" aria-hidden="true">
			<span class="pad-stick"><kbd>LS ↕↔</kbd><kbd>RS ↕</kbd>{t('pad.scroll')}</span>
			<kbd>{gamepad === 'ps' ? '✕' : gamepad === 'switch' ? 'B' : 'A'}</kbd>{t('common.select')}
			<kbd>{gamepad === 'ps' ? '○' : gamepad === 'switch' ? 'A' : 'B'}</kbd>{t('browse.back')}
			<span class="pad-nav"><kbd>{gamepad === 'ps' ? 'L1 / R1' : gamepad === 'switch' ? 'L / R' : 'LB / RB'}</kbd>{t('nav.sections')}</span>
			<span class="pad-music"><kbd>{gamepad === 'ps' ? '□' : gamepad === 'switch' ? 'Y' : 'X'}</kbd>{t('settings.music.title')}</span>
			<span class="pad-play"><kbd>{gamepad === 'ps' ? '□' : gamepad === 'switch' ? 'Y' : 'X'}</kbd>{t('common.play')}</span>
			<span class="pad-actions"><kbd>{gamepad === 'ps' ? '□' : gamepad === 'switch' ? 'Y' : 'X'}</kbd>{t('content.col.actions')}</span>
			<span class="pad-slider"><kbd>← →</kbd></span>
			<span class="pad-settings"><kbd>{gamepad === 'ps' ? 'Options' : gamepad === 'switch' ? '+' : '☰'}</kbd>{t('nav.settings')}</span>
		</div>
	{/if}
</div>
{/if}

<style>
	:global(html[data-pad] :focus:not([role="dialog"], body, html)),
	:global(html[data-pad] .switch:focus-within) {
		outline: 2px solid var(--ui-accent) !important;
		outline-offset: -2px !important;
		scroll-margin: 8px 8px 54px;
	}

	:global(html[data-pad] :is(.ui-btn--accent, .ui-ears, .tab--active, .titlebar__btn--close, .keys button):focus) {
		outline-color: currentColor !important;
	}

	:global(html[data-pad] .frame .ui-ears:focus .ui-ears__skin::before) {
		animation: none !important;
	}

	.pad-help {
		position: fixed;
		bottom: 10px;
		right: 14px;
		z-index: 10000;
		display: flex;
		flex-wrap: wrap;
		max-width: calc(100vw - 28px);
		align-items: center;
		gap: 6px;
		padding: 7px 13px;
		border-radius: 14px;
		background: var(--ui-surface);
		color: var(--ui-text);
		box-shadow: 0 3px 18px #0004;
		font-size: 12px;
		font-weight: 600;
		pointer-events: none;
	}

	.pad-help span {
		display: none;
		align-items: center;
		gap: 6px;
		margin-left: 8px;
	}

	.pad-help .pad-stick,
	.pad-help .pad-nav,
	.pad-help .pad-settings,
	.frame:has(:global([data-pad-music]:focus)) .pad-music,
	.frame:has(:global([data-pad-project]:focus button:enabled)) .pad-actions,
	.frame:has(:global(li:focus-within [data-pad-play]), :global(.hero:focus-within [data-pad-primary])) .pad-play,
	.frame:has(:global([role="slider"]:focus)) .pad-slider {
		display: inline-flex;
	}

	.frame:has(:global([data-pad-music]:focus), :global([role="slider"]:focus), :global([data-music-panel]:focus-within)) .pad-nav,
	.frame:has(:global([aria-modal="true"]), :global([data-pad-menu]), :global([data-music-panel]:focus-within)) .pad-settings {
		display: none;
	}

	.pad-help kbd {
		padding: 2px 6px;
		border-radius: 8px;
		color: var(--ui-on-accent);
		background: var(--ui-accent);
		font: inherit;
		font-weight: 800;
	}

	.pad-help kbd:not(:first-child) {
		margin-left: 8px;
	}

	.frame {
		position: relative;
		isolation: isolate;
		display: flex;
		flex-direction: column;
		height: 100vh;
		background: var(--ui-rail);
		color: var(--ui-text);
	}

	.frame--picture :global(.titlebar),
	.frame--picture :global(.side) {
		--ui-text-soft: var(--ui-text-strong);
		--ui-text-muted: var(--ui-text-strong);
		background: transparent;
	}

	.frame--picture .frame__main {
		--ui-text-soft: var(--ui-text);
		--ui-text-muted: var(--ui-text);
		background: color-mix(in srgb, var(--ui-bg) 25%, transparent);
	}

	.frame__stage {
		position: relative;
		display: flex;
		flex: 1;
		flex-direction: column;
		min-height: 0;
	}

	.frame__body {
		display: flex;
		flex: 1;
		min-height: 0;
		padding: 0 12px 12px 0;
	}

	:global(:root:not([data-theme='light'])) .frame--picture .frame__main {
		background: color-mix(in srgb, var(--ui-surface-hover) 34%, transparent);
	}

	.frame__asks {
		flex-shrink: 0;
		margin: 0 12px;
	}

	.frame__asks:empty {
		display: none;
	}

	.frame__main {
		display: flex;
		flex-direction: column;
		flex: 1;
		min-width: 0;
		min-height: 0;
		overflow: hidden;
		border-radius: 18px;
		background: var(--ui-bg);
	}

	.frame__page {
		display: flex;
		flex-direction: column;
		flex: 1;
		min-width: 0;
		min-height: 0;
		overflow: hidden;
		padding: 18px 20px;
	}
</style>
