<script lang="ts" generics="Id extends string">
	import type { Snippet } from 'svelte';
	import { fly } from 'svelte/transition';
	import { tip } from '#lib/ui/tooltip.ts';

	type Tab = { id: Id; name: string; tint: string; hint?: string; dot?: boolean };

	let { tabs, active, label, gap, row = 0, picture, onpick }: { tabs: Tab[]; active: Id; label: string; gap: number; row?: number; picture: Snippet<[Id]>; onpick: (id: Id, top: number) => void } = $props();

	const FIRST = 48;
	const SECOND = 42;
	const bar = $derived(row ? SECOND : FIRST);
	const above = $derived(row ? FIRST - 2 : 0);

	let mark = $state<HTMLElement | null>(null);
	let pinned = $state(false);
	let lift = $state(0);

	function offset(el: HTMLElement, list: HTMLElement): number {
		const topline = parseFloat(list.style.getPropertyValue('--topline-h')) || 56;
		return el.getBoundingClientRect().top - list.getBoundingClientRect().top - topline - above;
	}

	$effect(() => {
		const el = mark;
		const list = el?.closest<HTMLElement>('.lists');
		if (!el || !list) return;
		const look = () => {
			const left = offset(el, list);
			pinned = left < bar + gap - 2;
			lift = Math.min(bar + gap, Math.max(0, left));
		};
		look();
		list.addEventListener('scroll', look, { passive: true });
		const watch = new ResizeObserver(look);
		watch.observe(list);
		return () => {
			list.removeEventListener('scroll', look);
			watch.disconnect();
		};
	});

	function pick(id: Id) {
		const list = mark?.closest<HTMLElement>('.lists');
		if (!mark || !list) return;
		onpick(id, Math.max(0, Math.ceil(list.scrollTop + offset(mark, list) - bar - 6)));
	}
</script>

<div class="mark" style:margin-bottom="-{gap}px" bind:this={mark}></div>
<div class="pin" class:pin--second={row > 0} style:--above="{above}px" style:margin-bottom="-{gap}px">
	{#if pinned}
		<div class="bar" style:height="{bar}px" style:top="-{lift}px" role="group" aria-label={label} transition:fly={{ y: -6, duration: 140 }}>
			{#each tabs as tab (tab.id)}
				<button type="button" class="tab" class:tab--active={tab.id === active} style:--tint={tab.tint} aria-label={tab.name} aria-pressed={tab.id === active} onclick={() => pick(tab.id)} use:tip={{ text: tab.hint ?? tab.name, side: 'bottom' }}>
					<span class="tab__pic">{@render picture(tab.id)}</span>
					{#if tab.dot}<span class="tab__dot" aria-hidden="true"></span>{/if}
				</button>
			{/each}
		</div>
	{/if}
</div>

<style>
	.mark {
		height: 0;
	}

	.pin {
		position: sticky;
		top: calc(var(--topline-h, 56px) + var(--above) - 1px);
		z-index: 3;
		container-type: inline-size;
		flex-shrink: 0;
		height: 0;
	}

	.pin--second {
		z-index: 2;
	}

	.bar {
		position: absolute;
		right: 0;
		left: 0;
		display: flex;
		gap: 4px;
		box-sizing: border-box;
		padding: 6px 4px;
	}

	.bar::before {
		content: '';
		position: absolute;
		inset: 0 -14px;
		z-index: -1;
		background: color-mix(in srgb, var(--ui-bg) 88%, transparent);
		-webkit-backdrop-filter: blur(16px);
		backdrop-filter: blur(16px);
		box-shadow: 0 10px 24px -14px rgb(0 0 0 / 0.55);
		pointer-events: none;
	}

	.tab {
		position: relative;
		display: flex;
		flex: 1 1 0;
		align-items: center;
		justify-content: center;
		min-width: 0;
		max-width: 54px;
		padding: 3px;
		border: 0;
		border-radius: 10px;
		background: color-mix(in srgb, var(--tint) 26%, var(--ui-surface));
		color: var(--ui-text-strong);
		font: inherit;
		font-size: 12px;
		font-weight: 700;
		cursor: pointer;
		transition: background-color 0.15s ease;
	}

	.tab:hover {
		background: color-mix(in srgb, var(--tint) 46%, var(--ui-surface));
	}

	.tab:focus-visible {
		outline: 2px solid var(--ui-accent);
		outline-offset: 1px;
	}

	.tab--active,
	.tab--active:hover {
		background: color-mix(in srgb, var(--tint) 52%, var(--ui-surface));
		box-shadow: inset 0 0 0 2px var(--tint);
	}

	.tab__pic {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		width: 22px;
		height: 26px;
	}

	.tab__pic :global(img) {
		max-width: 100%;
		max-height: 100%;
		object-fit: contain;
		pointer-events: none;
	}

	.pin--second .tab__pic {
		height: 20px;
		color: color-mix(in srgb, var(--tint) 70%, var(--ui-text-strong));
	}

	@container (max-width: 560px) {
		.pin--second .bar {
			gap: 3px;
		}

		.pin--second .tab {
			padding: 2px 0;
		}
	}

	.tab__dot {
		position: absolute;
		top: 1px;
		right: 1px;
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: var(--ui-accent);
		box-shadow: 0 0 0 2px var(--ui-surface);
	}
</style>
