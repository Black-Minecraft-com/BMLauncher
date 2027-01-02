<script lang="ts">
	import { Music } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { music } from '#lib/music/music.svelte.ts';

	let { row = false, narrow = false, onenter, onleave }: { row?: boolean; narrow?: boolean; onenter: (at: HTMLElement, immediate?: boolean) => void; onleave: () => void } = $props();

	const label = $derived(t(music.on ? 'music.off' : 'music.on'));
</script>

<button type="button" class="note" data-pad-music class:note--row={row} class:note--narrow={narrow} class:note--off={!music.on} aria-label={label} aria-pressed={music.on} onpointerenter={(e) => onenter(e.currentTarget)} onpointerleave={onleave} onclick={() => music.set(!music.on)}
	onkeydown={e => {
		if (e.key !== 'ContextMenu') return;
		e.preventDefault();
		onenter(e.currentTarget, true);
	}}>
	<span class="icon"><Music size={row ? 19 : 16} strokeWidth={1.8} /></span>
	{#if row && !narrow}<span>{t('settings.music.title')}</span>{/if}
</button>

<style>
	.note {
		position: absolute;
		bottom: 0;
		left: 6px;
		z-index: 2;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		padding: 0;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-muted);
		opacity: 0.7;
		cursor: pointer;
		transition: color 0.12s ease, opacity 0.12s ease;
	}

	.note:hover {
		color: var(--ui-text-strong);
		opacity: 1;
	}

	.icon {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.note--row {
		position: static;
		justify-content: flex-start;
		gap: 12px;
		width: 100%;
		height: 38px;
		padding: 0 12px;
		border-radius: 10px;
		font: inherit;
		font-size: 14px;
		font-weight: 500;
		opacity: 1;
	}

	.note--row:hover {
		background: var(--ui-surface);
	}

	.note--narrow {
		justify-content: center;
		padding: 0;
	}

	.note--off .icon::after {
		position: absolute;
		width: 20px;
		height: 2px;
		border-radius: 1px;
		background: currentColor;
		content: '';
		transform: rotate(45deg);
	}
</style>
