<script lang="ts" module>
	import { MAC } from './platform';

	if (MAC && typeof document !== 'undefined') document.documentElement.classList.add('mac');
</script>

<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { onMount } from 'svelte';
	import { Copy, Minus, Square, X } from '@lucide/svelte';
	import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
	import { APP_NAME } from './nav';
	import { appIcon } from './appIcon.svelte.ts';
	import { closeHover, watchMacClose } from './closeHover.svelte.ts';
	import { padMode } from './padMode.svelte.ts';

	import FriendsMenu from './worldcall/FriendsMenu.svelte';

	let { subtitle = null, friends = false }: { subtitle?: string | null; friends?: boolean } = $props();


	let maximized = $state(false);
	let native = $state(false);

	async function currentWindow() {
		const { getCurrentWindow } = await import('@tauri-apps/api/window');
		return getCurrentWindow();
	}

	onMount(() => {
		const stopMac = MAC ? watchMacClose() : undefined;
		if (!MAC) void appIcon.load();
		native = isTauriAvailable();
		if (!native) return stopMac;
		let stop: (() => void) | undefined;
		let cancelled = false;
		void (async () => {
			try {
				const win = await currentWindow();
				maximized = await win.isMaximized();
				const unlisten = await win.onResized(async () => {
					maximized = await win.isMaximized();
				});
				if (cancelled) unlisten();
				else stop = unlisten;
			} catch {
				native = false;
			}
		})();
		return () => {
			stopMac?.();
			cancelled = true;
			stop?.();
		};
	});

	async function minimize() {
		(await currentWindow()).minimize();
	}

	async function toggleMaximize() {
		const win = await currentWindow();
		if (await win.isMaximized()) await win.unmaximize();
		else await win.maximize();
	}

	let snapTimer: ReturnType<typeof setTimeout> | undefined;

	function snapLater() {
		clearTimeout(snapTimer);
		snapTimer = setTimeout(() => void invoke('window_snap_layouts').catch(() => {}), 550);
	}

	function snapCancel() {
		clearTimeout(snapTimer);
	}

	async function close() {
		closeHover.on = false;
		(await currentWindow()).close();
	}
</script>

<header class="titlebar" class:titlebar--mac={MAC} data-tauri-drag-region>
	{#if !MAC}<span class="titlebar__logo" class:titlebar__logo--dragon={appIcon.dragon} aria-hidden="true"></span>{/if}
	<span class="titlebar__name" data-tauri-drag-region>{APP_NAME}</span>
	{#if friends}<FriendsMenu />{/if}
	{#if subtitle}<span class="titlebar__sub" data-tauri-drag-region>{MAC ? '— ' : ''}{subtitle}</span>{/if}
	{#if native && (!MAC || padMode.family)}
		<div class="titlebar__controls">
			<button type="button" class="titlebar__btn" aria-label={t('window.minimize')} onclick={minimize}>
				<Minus size={15} />
			</button>
			<button
				type="button"
				class="titlebar__btn"
				aria-label={maximized ? t('window.restore') : t('window.maximize')}
				onclick={() => {
					snapCancel();
					void toggleMaximize();
				}}
				onpointerenter={snapLater}
				onpointerleave={snapCancel}
				onpointerdown={snapCancel}
			>
				{#if maximized}
					<Copy size={13} />
				{:else}
					<Square size={13} />
				{/if}
			</button>
			<button
				type="button"
				class="titlebar__btn titlebar__btn--close"
				aria-label={t('common.close')}
				onclick={close}
				onfocus={() => { if (padMode.family) closeHover.on = true; }}
				onblur={() => (closeHover.on = false)}
				onpointerenter={() => (closeHover.on = true)}
				onpointerleave={() => (closeHover.on = false)}
			>
				<X size={16} />
			</button>
		</div>
	{/if}
</header>

<style>
	.titlebar {
		display: flex;
		align-items: center;
		gap: 10px;
		height: var(--ui-titlebar);
		padding-left: 18px;
		background: var(--ui-rail);
		color: var(--ui-text-muted);
		user-select: none;
		flex-shrink: 0;
	}

	.titlebar__name {
		color: var(--ui-text-strong);
		font-family: var(--ui-head);
		font-size: 21px;
		font-weight: 800;
		line-height: 1;
	}

	.titlebar--mac {
		justify-content: center;
		gap: 5px;
		padding: 0 84px;
		border-bottom: 1px solid rgb(0 0 0 / 0.25);
	}

	.titlebar--mac .titlebar__name {
		color: var(--ui-text-soft);
		font-size: 13px;
		font-weight: 600;
		letter-spacing: 0;
	}

	.titlebar--mac .titlebar__sub {
		font-size: 13px;
		font-weight: 500;
	}

	.titlebar__sub {
		min-width: 0;
		overflow: hidden;
		color: var(--ui-text-muted);
		font-size: 14px;
		font-weight: 600;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.titlebar__logo {
		width: 30px;
		height: 30px;
		background: image-set(url('/logo-30.png') 1x, url('/logo-60.png') 2x) no-repeat center / contain;
	}

	.titlebar__logo--dragon {
		background-image: image-set(url('/logo-dragon-30.png') 1x, url('/logo-dragon-60.png') 2x);
	}

	.titlebar__controls {
		display: flex;
		align-items: center;
		gap: 9px;
		margin-left: auto;
		padding-right: 12px;
	}

	.titlebar__btn {
		--tilt: -4deg;
		display: grid;
		place-items: center;
		width: 34px;
		height: 26px;
		padding: 0;
		border: 2px solid var(--ui-ink);
		border-radius: 9px;
		background: var(--ui-surface);
		box-shadow: 2px 2px 0 var(--ui-ink);
		color: var(--ui-text-soft);
		cursor: pointer;
		transform: rotate(var(--tilt));
		transition:
			transform 0.2s cubic-bezier(0.3, 1.6, 0.5, 1),
			box-shadow 0.12s ease,
			background-color 0.15s ease,
			color 0.15s ease;
	}

	.titlebar__btn:nth-child(2) {
		--tilt: 3deg;
	}

	.titlebar__btn:nth-child(3) {
		--tilt: -2deg;
	}

	:global(:root.ui-straight) .titlebar__btn {
		--tilt: 0deg;
	}

	.titlebar__btn:hover {
		background: var(--ui-chip);
		box-shadow: 3px 3px 0 var(--ui-ink);
		color: var(--ui-text-strong);
	}

	.titlebar__btn:active {
		box-shadow: 0 0 0 var(--ui-ink);
		transform: translate(2px, 2px);
	}

	.titlebar__btn--close:hover {
		background: #e81123;
		color: #fff;
		animation: close-wiggle 0.35s ease;
	}

	.titlebar__btn:focus-visible {
		outline: 2px solid var(--ui-accent);
		outline-offset: 2px;
	}

	@keyframes close-wiggle {
		0%,
		100% {
			transform: rotate(calc(var(--tilt) * -1)) translate(-1px, -1px);
		}
		30% {
			transform: rotate(8deg) translate(-1px, -1px);
		}
		60% {
			transform: rotate(-6deg) translate(-1px, -1px);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.titlebar__btn {
			transition: none;
			animation: none !important;
		}
	}
</style>
