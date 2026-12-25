<script lang="ts">
	import { Minus, Plus } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';

	let { value, least = 1, most, label, shown, onset }: { value: number; least?: number; most: number; label: string; shown?: string; onset: (next: number) => void } = $props();

	let typing = $state(false);

	function commit(e: Event & { currentTarget: HTMLInputElement }) {
		const next = Number.parseInt(e.currentTarget.value, 10);
		if (Number.isFinite(next)) onset(Math.max(least, Math.min(most, next)));
		e.currentTarget.value = String(value);
	}
</script>

<div class="count" role="group" aria-label={label}>
	<button type="button" aria-label={t('recipes.less')} disabled={value <= least} onclick={() => onset(value - 1)}><Minus size={13} strokeWidth={3} /></button>
	<input
		type="text"
		inputmode="numeric"
		maxlength="3"
		aria-label={label}
		value={typing || !shown ? value : shown}
		onfocus={(e) => {
			typing = true;
			const { currentTarget } = e;
			queueMicrotask(() => currentTarget.select());
		}}
		onblur={() => (typing = false)}
		onchange={commit}
		onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()}
	/>
	<button type="button" aria-label={t('recipes.moreCount')} disabled={value >= most} onclick={() => onset(value + 1)}><Plus size={13} strokeWidth={3} /></button>
</div>

<style>
	.count {
		display: flex;
		align-items: center;
		flex-shrink: 0;
		border-radius: 9px;
		background: var(--ui-ink);
	}

	button {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 28px;
		padding: 0;
		border: 0;
		background: none;
		color: #ffffff;
		cursor: pointer;
	}

	button:disabled {
		opacity: 0.35;
		cursor: default;
	}

	input {
		width: 32px;
		height: 28px;
		box-sizing: border-box;
		padding: 0;
		border: 0;
		outline: none;
		background: none;
		color: #ffffff;
		font: 800 13px/1 var(--ui-head);
		text-align: center;
		user-select: text;
	}

	input:focus {
		box-shadow: inset 0 -2px 0 var(--ui-accent);
	}
</style>
