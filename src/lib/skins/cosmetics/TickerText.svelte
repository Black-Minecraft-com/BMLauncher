<script lang="ts">
	import { onDestroy, untrack } from 'svelte';
	import { fly } from 'svelte/transition';
	import { Glasses } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { Cosmetic } from './catalog';
	import { wardrobe } from './wardrobe.svelte.ts';

	let { item }: { item: Cosmetic } = $props();

	const PAUSE = 400;
	const show = (text: string | undefined) => (text ?? '').replaceAll('_', ' ').toUpperCase();

	let typed = $state(untrack(() => show(item.inscription?.text)));
	let focused = $state(false);
	let timer: ReturnType<typeof setTimeout> | undefined;

	const text = $derived((wardrobe.ticker?.tidy(typed) ?? '').replace(/_$/, ''));
	const rude = $derived(!!text && !wardrobe.ticker?.allows(text));

	$effect(() => {
		const saved = item.inscription?.text ?? '';
		untrack(() => {
			if (timer === undefined && !rude && saved !== text) typed = show(saved);
		});
	});

	function save() {
		if (timer === undefined) return;
		clearTimeout(timer);
		timer = undefined;
		if (!rude) wardrobe.write(item, text);
	}

	function input(event: Event & { currentTarget: HTMLInputElement }) {
		typed = show(wardrobe.ticker?.tidy(event.currentTarget.value));
		event.currentTarget.value = typed;
		clearTimeout(timer);
		timer = setTimeout(save, PAUSE);
	}

	onDestroy(save);
</script>

<div class="ticker" transition:fly={{ y: -4, duration: 160 }}>
	<label class="ticker__label" for="ticker-text"><Glasses size={16} />{t('cosmetics.ticker')}</label>
	<input
		id="ticker-text"
		class="ui-input ticker__input"
		value={typed}
		maxlength={wardrobe.ticker?.max}
		placeholder="BLAU ♥ BM"
		autocomplete="off"
		spellcheck="false"
		aria-invalid={rude}
		aria-describedby={focused || rude ? 'ticker-hint' : undefined}
		oninput={input}
		onfocus={() => (focused = true)}
		onblur={() => {
			focused = false;
			save();
		}}
	/>
	{#if focused || rude}
		<span id="ticker-hint" class="ticker__hint" class:ticker__hint--rude={rude} role="status">{t(rude ? 'cosmetics.tickerRude' : 'cosmetics.tickerHint')}</span>
	{/if}
</div>

<style>
	.ticker {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 4px 10px;
		width: 100%;
		padding: 8px 12px;
		border-radius: var(--ui-radius-lg);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.ticker__label {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		color: var(--ui-text-strong);
		font-size: 13px;
		font-weight: 600;
	}

	.ticker__input {
		flex: 1;
		min-width: 0;
		letter-spacing: 0.12em;
	}

	.ticker__hint {
		flex-basis: 100%;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.ticker__hint--rude {
		color: var(--ui-danger, #ff7a7a);
	}
</style>
