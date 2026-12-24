<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { ChevronLeft, ChevronRight } from '@lucide/svelte';
	import { tip } from '../tooltip';

	let { page, pages, onpage, top = false }: { page: number; pages: number; onpage: (page: number) => void; top?: boolean } = $props();

	type Item = { type: 'page'; page: number } | { type: 'gap'; key: string };

	const items = $derived.by((): Item[] => {
		if (pages <= 1) return [];
		const set = new Set<number>([1, pages]);
		for (let i = page - 1; i <= page + 1; i++) if (i >= 1 && i <= pages) set.add(i);
		const sorted = [...set].sort((a, b) => a - b);
		const out: Item[] = [];
		sorted.forEach((p, i) => {
			if (i > 0 && p - sorted[i - 1] > 1) out.push({ type: 'gap', key: `gap-${p}` });
			out.push({ type: 'page', page: p });
		});
		return out;
	});

	let editing = $state(false);
	let draft = $state('');

	function go(target: number) {
		const next = Math.min(Math.max(1, target), pages);
		if (next !== page) onpage(next);
	}

	function commit() {
		editing = false;
		const n = Number.parseInt(draft, 10);
		if (Number.isFinite(n)) go(n);
	}
</script>

{#if pages > 1}
	<nav class="pager" class:pager--top={top} aria-label={t('pager.pages')}>
		<div class="pager__track">
		<button type="button" class="pager__btn" aria-label={t('pager.back')} disabled={page <= 1} onclick={() => go(page - 1)}>
			<ChevronLeft size={16} />
		</button>
		{#each items as item (item.type === 'page' ? `p${item.page}` : item.key)}
			{#if item.type === 'gap'}
				<span class="pager__gap">…</span>
			{:else if item.page === page && editing}
				<input
					class="pager__input"
					inputmode="numeric"
					bind:value={draft}
					onblur={commit}
					onkeydown={(e) => {
						if (e.key === 'Enter') commit();
						if (e.key === 'Escape') editing = false;
					}}
					use:focusSelect
				/>
			{:else}
				<button
					type="button"
					class="pager__btn"
					class:pager__btn--active={item.page === page}
					aria-current={item.page === page ? 'page' : undefined}
					use:tip={{ text: item.page === page ? t('pager.enter') : '', side: 'top' }}
					onclick={() => {
						if (item.page === page) {
							draft = String(page);
							editing = true;
						} else go(item.page);
					}}
				>
					{item.page}
				</button>
			{/if}
		{/each}
		<button type="button" class="pager__btn" aria-label={t('pager.next')} disabled={page >= pages} onclick={() => go(page + 1)}>
			<ChevronRight size={16} />
		</button>
		</div>
	</nav>
{/if}

<script lang="ts" module>
	function focusSelect(node: HTMLInputElement) {
		queueMicrotask(() => {
			node.focus();
			node.select();
		});
	}
</script>

<style>
	.pager {
		display: flex;
		justify-content: center;
		padding: 18px 0 6px;
	}

	.pager--top {
		justify-content: flex-end;
		padding: 0 0 12px;
	}

	.pager__track {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		padding: 4px 6px 6px 4px;
		border-radius: var(--ui-radius);
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	.pager__btn,
	.pager__input {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 32px;
		height: 30px;
		padding: 0 9px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		transition:
			background-color 0.12s ease,
			color 0.12s ease,
			transform 0.15s ease;
	}

	.pager--top .pager__btn,
	.pager--top .pager__input {
		min-width: 28px;
		height: 26px;
		padding: 0 7px;
		font-size: 12px;
	}

	.pager__btn {
		cursor: pointer;
	}

	.pager__btn:hover:not(:disabled) {
		color: var(--ui-text-strong);
	}

	.pager__btn:active:not(:disabled) {
		transform: scale(0.94);
	}

	.pager__btn:disabled {
		opacity: 0.35;
		cursor: default;
	}

	.pager__btn--active,
	.pager__btn--active:hover:not(:disabled) {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-weight: 700;
	}

	.pager__input {
		width: 52px;
		outline: none;
		background: var(--ui-chip);
		color: var(--ui-text-strong);
		text-align: center;
	}

	.pager__gap {
		min-width: 18px;
		color: var(--ui-text-muted);
		text-align: center;
	}
</style>
