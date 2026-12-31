<script lang="ts" module>
	const open: object[] = [];
</script>

<script lang="ts">
	import { onMount, type Snippet } from 'svelte';
	import { fade } from 'svelte/transition';
	import { Minus, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { foldToCorner } from './foldCorner';
	import MacClose from './MacClose.svelte';
	import { MAC } from './platform';
	import { tip } from './tooltip';

	let {
		title,
		onclose,
		children,
		actions,
		wide = false,
		huge = false,
		bare = false,
		fit = false,
		locked = false,
		above = false,
		outside = false,
		folds = false
	}: {
		title: string;
		onclose: () => void;
		children: Snippet;
		actions?: Snippet;
		wide?: boolean;
		huge?: boolean;
		bare?: boolean;
		fit?: boolean;
		locked?: boolean;
		above?: boolean;
		outside?: boolean;
		folds?: boolean;
	} = $props();

	let dialog = $state<HTMLElement>();
	let folding = $state(false);

	async function tryClose() {
		if (locked || folding) return;
		if (folds && dialog) {
			folding = true;
			await foldToCorner(dialog);
			if (!dialog) return;
		}
		onclose();
	}

	const self = {};

	onMount(() => {
		open.push(self);
		if (folds && dialog) void foldToCorner(dialog, true);
		return () => {
			const i = open.indexOf(self);
			if (i >= 0) open.splice(i, 1);
		};
	});

	function onKey(e: KeyboardEvent) {
		if (e.key !== 'Escape' || e.defaultPrevented || open[open.length - 1] !== self) return;
		e.preventDefault();
		tryClose();
	}
</script>

<svelte:window onkeydown={onKey} />

<div
	class="overlay"
	class:overlay--above={above}
	class:overlay--folding={folding}
	transition:fade={{ duration: 100 }}
	role="presentation"
	onpointerdown={(e) => {
		if (outside && e.button === 0 && e.target === e.currentTarget) tryClose();
	}}
>
	<div
		bind:this={dialog}
		inert={folding}
		class="dialog"
		class:dialog--wide={wide}
		class:dialog--huge={huge}
		class:dialog--bare={bare}
		class:dialog--fit={fit}
		role="dialog"
		aria-modal="true"
		aria-label={title}
		tabindex="-1"
		onclick={(e) => e.stopPropagation()}
		onkeydown={(e) => {
			onKey(e);
			if (e.key !== 'Escape' || open[open.length - 1] === self) e.stopPropagation();
		}}
	>
		{#if !bare}
		<div class="dialog__head" class:dialog__head--mac={MAC}>
			{#if MAC && !locked && !folds}
				<MacClose onclick={onclose} />
			{/if}
			<h2 class="dialog__title">{title}</h2>
			{#if !locked && folds}
				<button type="button" class="ui-icon-btn dialog__close" aria-label={t('import.hide')} use:tip={{ text: t('import.hide'), side: 'left' }} onclick={tryClose}>
					<Minus size={16} />
				</button>
			{:else if !locked && !MAC}
				<button type="button" class="ui-icon-btn dialog__close" aria-label={t('common.close')} onclick={onclose}>
					<X size={16} />
				</button>
			{/if}
		</div>
		{/if}
		<div class="dialog__body">{@render children()}</div>
		{#if actions}
			<div class="dialog__actions">{@render actions()}</div>
		{/if}
	</div>
</div>

<style>
	.overlay {
		position: fixed;
		inset: var(--ui-titlebar) 0 0 0;
		z-index: 50;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 20px;
		background: rgb(8 4 7 / 0.66);
	}

	.overlay--folding {
		background: transparent;
		transition: background-color 0.35s ease;
	}

	.overlay--above {
		z-index: 70;
	}

	.dialog {
		display: flex;
		flex-direction: column;
		gap: 14px;
		width: min(420px, 100%);
		max-height: calc(100vh - var(--ui-titlebar) - 40px);
		padding: 18px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-pop-shadow);
		outline: none;
	}

	.dialog--wide {
		width: min(620px, 100%);
	}

	.dialog--huge {
		width: min(940px, 100%);
		height: min(720px, calc(100vh - var(--ui-titlebar) - 60px));
	}

	.dialog--bare {
		width: min(1080px, 100%);
		height: min(860px, calc(100vh - var(--ui-titlebar) - 40px));
		padding: 0;
		overflow: hidden;
	}

	.dialog--huge .dialog__body {
		flex: 1;
	}

	.dialog--fit {
		width: min(940px, 100%);
	}

	.dialog--fit .dialog__body {
		display: flex;
		flex-direction: column;
		min-height: 0;
	}

	.dialog:not(.dialog--huge, .dialog--fit) .dialog__body {
		overflow-y: auto;
		overscroll-behavior: contain;
		margin: -6px -10px -6px -8px;
		padding: 6px 10px 6px 8px;
	}

	.dialog:not(.dialog--huge, .dialog--fit) .dialog__body > :global(*) {
		flex-shrink: 0;
	}

	.dialog__head {
		flex-shrink: 0;
		display: flex;
		align-items: center;
		gap: 12px;
		margin: -4px -6px 0 0;
	}

	.dialog__head--mac {
		margin: -2px 0 0 -2px;
		gap: 14px;
	}

	.dialog__close {
		flex-shrink: 0;
		margin-left: auto;
	}

	.dialog__title {
		flex: 1;
		min-width: 0;
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 18px;
		font-weight: 800;
	}

	.dialog__body {
		min-height: 0;
		display: flex;
		flex-direction: column;
		gap: 12px;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	.dialog__actions {
		flex-shrink: 0;
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: 12px;
		padding: 4px 6px 6px 4px;
	}

	.dialog__actions :global(.ui-btn) {
		--tilt: -1.6deg;
		padding: 8px 15px;
		font-weight: 700;
		box-shadow:
			0 0 0 2px var(--ui-ink),
			2px 2px 0 2px var(--ui-ink);
		transform: rotate(var(--tilt));
		transition:
			transform 0.2s cubic-bezier(0.3, 1.6, 0.5, 1),
			box-shadow 0.12s ease,
			background-color 0.15s ease;
	}

	.dialog__actions :global(.ui-btn:nth-child(even)) {
		--tilt: 1.4deg;
	}

	.dialog__actions :global(.ui-btn:hover:not(:disabled)) {
		box-shadow:
			0 0 0 2px var(--ui-ink),
			3px 3px 0 2px var(--ui-ink);
	}

	.dialog__actions :global(.ui-btn:active:not(:disabled)) {
		transform: translate(2px, 2px);
		box-shadow: 0 0 0 2px var(--ui-ink);
	}

	.dialog__actions :global(.ui-btn:disabled) {
		opacity: 1;
		background: transparent;
		box-shadow: none;
		outline: 2px dashed color-mix(in srgb, var(--ui-ink) 55%, var(--ui-text-muted));
		outline-offset: 0;
		color: var(--ui-text-muted);
	}
</style>
