<script lang="ts">
	import { flip } from 'svelte/animate';
	import { ChevronDown, ChevronUp, Eye, EyeOff, GripVertical, Lock, Plus, RotateCcw } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { NAV_ITEMS } from '#lib/ui/nav.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import { HIDEABLE_NAV, isDefaultNavOrder, navOrder, resetNavOrder, setNavHidden, setNavOrder, type MovableNav } from '#lib/ui/navOrder.svelte.ts';
	import { logUi } from '#lib/ui/uiLog.ts';

	const home = NAV_ITEMS.find((i) => i.href === '/')!;
	const items = $derived(navOrder.list.map((href) => NAV_ITEMS.find((i) => i.href === href)!));
	const isDefault = $derived(isDefaultNavOrder(navOrder.list) && navOrder.hidden.length === 0);

	let dragging = $state<MovableNav | null>(null);
	let moved = false;
	const rows = new Map<string, HTMLElement>();

	function rowRef(node: HTMLElement, href: MovableNav) {
		rows.set(href, node);
		const down = (e: PointerEvent) => {
			if ((e.target as HTMLElement).closest('.arrow, .eye')) return;
			grab(e, href);
		};
		node.addEventListener('pointerdown', down);
		return {
			destroy: () => {
				node.removeEventListener('pointerdown', down);
				rows.delete(href);
			}
		};
	}

	function move(from: number, to: number) {
		if (to < 0 || to >= navOrder.list.length || from === to) return;
		const next = [...navOrder.list];
		const [x] = next.splice(from, 1);
		next.splice(to, 0, x);
		setNavOrder(next);
		moved = true;
	}

	function nudge(href: MovableNav, dir: -1 | 1) {
		const i = navOrder.list.indexOf(href);
		move(i, i + dir);
		logUi(`Левое меню: новый порядок — ${navOrder.list.join(', ')}`);
	}

	function grab(e: PointerEvent, href: MovableNav) {
		if (e.button !== 0) return;
		e.preventDefault();
		dragging = href;
		moved = false;
	}

	function drag(e: PointerEvent) {
		if (!dragging) return;
		const from = navOrder.list.indexOf(dragging);
		for (const [i, href] of navOrder.list.entries()) {
			if (href === dragging) continue;
			const r = rows.get(href)?.getBoundingClientRect();
			if (!r) continue;
			const mid = r.top + r.height / 2;
			if ((i < from && e.clientY < mid) || (i > from && e.clientY > mid)) {
				move(from, i);
				return;
			}
		}
	}

	function drop() {
		if (!dragging) return;
		if (dragging && moved) logUi(`Левое меню: новый порядок — ${navOrder.list.join(', ')}`);
		dragging = null;
	}
</script>

<svelte:window onpointermove={drag} onpointerup={drop} onpointercancel={drop} onblur={drop} />

<div class="order" class:order--dragging={!!dragging}>
	<div class="row row--locked" use:tip={{ text: t('settings.navOrder.locked'), side: 'right' }}>
		<span class="row__grip"><Lock size={14} /></span>
		<home.icon size={18} strokeWidth={1.8} />
		<span class="row__label">{t(home.label)}</span>
	</div>

	{#each items as item, i (item.href)}
		{@const href = item.href as MovableNav}
		{@const hidden = navOrder.hidden.includes(href)}
		<div
			class="row"
			class:row--lifted={dragging === href}
			class:row--hidden={hidden}
			use:rowRef={href}
			animate:flip={{ duration: 200 }}
		>
			<button
				type="button"
				class="row__grip row__grip--live"
				aria-label={t('settings.navOrder.drag')}
				use:tip={{ text: t('settings.navOrder.drag'), side: 'left' }}
			>
				<GripVertical size={16} />
			</button>
			<item.icon size={18} strokeWidth={1.8} />
			<span class="row__label">{t(item.label)}</span>
			{#if HIDEABLE_NAV.includes(href)}
				<button
					type="button"
					class="eye"
					class:eye--off={hidden}
					aria-label={t(hidden ? 'settings.navOrder.show' : 'settings.navOrder.hide')}
					use:tip={{ text: t(hidden ? 'settings.navOrder.show' : 'settings.navOrder.hide'), side: 'top' }}
					onclick={() => setNavHidden(href, !hidden)}
				>
					{#if hidden}<EyeOff size={15} />{:else}<Eye size={15} />{/if}
				</button>
			{/if}
			<span class="row__arrows">
				<button
					type="button"
					class="arrow"
					disabled={i === 0}
					aria-label={t('settings.navOrder.up')}
					use:tip={{ text: t('settings.navOrder.up'), side: 'top' }}
					onclick={() => nudge(href, -1)}
				>
					<ChevronUp size={15} />
				</button>
				<button
					type="button"
					class="arrow"
					disabled={i === items.length - 1}
					aria-label={t('settings.navOrder.down')}
					use:tip={{ text: t('settings.navOrder.down'), side: 'top' }}
					onclick={() => nudge(href, 1)}
				>
					<ChevronDown size={15} />
				</button>
			</span>
		</div>
	{/each}

	<div class="row row--locked" use:tip={{ text: t('settings.navOrder.locked'), side: 'right' }}>
		<span class="row__grip"><Lock size={14} /></span>
		<Plus size={18} strokeWidth={1.8} />
		<span class="row__label">{t('instances.new')}</span>
	</div>
</div>

<div class="actions">
	<button type="button" class="ui-btn reset" disabled={isDefault} onclick={resetNavOrder}>
		<RotateCcw size={14} />
		{t('settings.navOrder.reset')}
	</button>
</div>

<style>
	.order {
		display: flex;
		flex-direction: column;
		gap: 4px;
		max-width: 380px;
		margin-top: 10px;
		padding: 6px;
		border-radius: var(--ui-radius);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
	}

	.order--dragging {
		cursor: grabbing;
		user-select: none;
	}

	.row {
		position: relative;
		display: flex;
		align-items: center;
		gap: 10px;
		height: 42px;
		padding: 0 6px;
		border-radius: 9px;
		background: transparent;
		color: var(--ui-text-strong);
		font-size: 13px;
		transition:
			background-color 0.15s ease,
			box-shadow 0.15s ease,
			transform 0.15s ease;
	}

	.row:not(.row--locked) {
		cursor: grab;
		touch-action: none;
		user-select: none;
	}

	.row:not(.row--locked):hover {
		background: var(--ui-surface-hover);
	}

	.order--dragging .row {
		cursor: grabbing;
	}

	.row--lifted,
	.row--lifted:not(.row--locked):hover {
		z-index: 1;
		background: var(--ui-accent-tint);
		box-shadow: 0 6px 18px rgb(0 0 0 / 0.22);
		color: var(--ui-accent);
		transform: scale(1.02);
	}

	.row--locked {
		color: var(--ui-text-muted);
		opacity: 0.55;
	}

	.row__grip {
		display: grid;
		place-items: center;
		width: 26px;
		height: 30px;
		padding: 0;
		border: 0;
		border-radius: 7px;
		background: transparent;
		color: inherit;
	}

	.row__grip--live {
		color: var(--ui-text-muted);
		cursor: inherit;
	}

	.row__grip--live:hover {
		color: var(--ui-text-strong);
	}

	.row__label {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.row__arrows {
		display: flex;
		gap: 2px;
		opacity: 0;
		transition: opacity 0.15s ease;
	}

	.row:hover .row__arrows,
	.row:focus-within .row__arrows {
		opacity: 1;
	}

	.arrow {
		display: grid;
		place-items: center;
		width: 26px;
		height: 26px;
		padding: 0;
		border: 0;
		border-radius: 7px;
		background: transparent;
		color: var(--ui-text-soft);
		cursor: pointer;
	}

	.arrow:hover:not(:disabled) {
		background: var(--ui-chip);
		color: var(--ui-text-strong);
	}

	.row--hidden :global(svg:not(.eye svg)),
	.row--hidden .row__label {
		opacity: 0.4;
	}

	.row--hidden .row__label {
		text-decoration: line-through;
	}

	.eye {
		display: grid;
		place-items: center;
		width: 26px;
		height: 26px;
		padding: 0;
		border: 0;
		border-radius: 7px;
		background: transparent;
		color: var(--ui-text-soft);
		cursor: pointer;
	}

	.eye:hover {
		background: var(--ui-chip);
		color: var(--ui-text-strong);
	}

	.eye--off {
		color: var(--ui-accent);
	}

	.arrow:disabled {
		opacity: 0.3;
		cursor: default;
	}

	.actions {
		margin-top: 10px;
	}

	.reset {
		gap: 6px;
		transition: opacity 0.2s ease;
	}

	.reset:disabled {
		opacity: 0.45;
	}
</style>
