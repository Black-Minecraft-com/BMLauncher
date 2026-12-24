<script lang="ts">
	import { ChevronLeft, ChevronRight } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '../tooltip.ts';
	import { ROUND, waitKey, type Hint } from './waitLines.ts';

	let { hint }: { hint: Hint } = $props();

	const LINE_MS = 10_000;
	const start = Math.floor(Math.random() * ROUND);
	let passed = $state(0);
	let reading = $state(false);
	let flipped = $state(false);

	$effect(() => {
		if (reading || flipped) return;
		const id = setInterval(() => passed++, LINE_MS);
		return () => clearInterval(id);
	});

	const text = $derived(t(waitKey(hint, start, passed)));

	function flip(by: number) {
		flipped = true;
		passed += by;
	}
</script>

<div class="wait" role="group" onpointerenter={() => (reading = true)} onpointerleave={() => (reading = false)}>
	<p class="wait__text">{text}</p>
	<button type="button" class="ui-icon-btn wait__flip" aria-label={t('wait.prev')} use:tip={t('wait.prev')} onclick={() => flip(-1)}><ChevronLeft size={15} /></button>
	<button type="button" class="ui-icon-btn wait__flip" aria-label={t('wait.next')} use:tip={t('wait.next')} onclick={() => flip(1)}><ChevronRight size={15} /></button>
</div>

<style>
	.wait {
		display: flex;
		align-items: center;
		gap: 2px;
	}

	.wait__text {
		flex: 1;
		min-width: 0;
		min-height: 2.9em;
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.45;
	}

	.wait__flip {
		width: 26px;
		height: 26px;
		flex-shrink: 0;
	}
</style>
