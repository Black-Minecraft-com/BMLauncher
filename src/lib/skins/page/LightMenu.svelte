<script lang="ts">
	import { Sun, SunDim } from '@lucide/svelte';
	import { fly } from 'svelte/transition';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { setDarkBackdrop, setRichStudio, studioPrefs } from '../studioPrefs.svelte.ts';

	let open = $state(false);
	let button = $state<HTMLButtonElement>();
	let menu = $state<HTMLElement>();

	function outside(e: PointerEvent) {
		const at = e.target as Node;
		if (open && !menu?.contains(at) && !button?.contains(at)) open = false;
	}

	function key(e: KeyboardEvent) {
		if (!open || e.key !== 'Escape') return;
		e.stopPropagation();
		open = false;
		button?.focus();
	}
</script>

<svelte:window onpointerdowncapture={outside} onkeydowncapture={key} />

<button bind:this={button} type="button" class="ui-btn" class:ui-btn--accent={open} aria-label={t('skins.light')} aria-expanded={open} onclick={() => (open = !open)} use:tip={{ text: open ? '' : t('skins.light'), side: 'top' }}>
	{#if studioPrefs.rich}<Sun size={15} />{:else}<SunDim size={15} />{/if}
</button>
{#if open}
	<div bind:this={menu} class="menu" role="group" aria-label={t('skins.light')} transition:fly={{ y: 6, duration: 140 }}>
		<Switch checked={studioPrefs.rich} onchange={setRichStudio}>{t('settings.preview.toggle')}</Switch>
		<Switch checked={studioPrefs.backdrop} onchange={setDarkBackdrop}>{t('settings.preview.backdrop')}</Switch>
	</div>
{/if}

<style>
	.menu {
		position: absolute;
		right: 0;
		bottom: calc(100% + 10px);
		left: 0;
		z-index: 5;
		display: grid;
		gap: 12px;
		box-sizing: border-box;
		width: min(340px, 100%);
		margin: 0 auto;
		padding: 14px 16px;
		border-radius: var(--ui-radius);
		background: var(--ui-chip);
		box-shadow: var(--ui-pop-shadow);
	}
</style>
