<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { ProjectPage } from './projectPage.svelte.ts';

	let { page, accent }: { page: ProjectPage; accent: { bg: string; fg: string } | null } = $props();

	const details = $derived(page.details);
	const tab = $derived(page.tab);
	const versions = $derived(page.versions);
	let nav = $state<HTMLElement | null>(null);
	let pillBox = $state<{ left: number; width: number } | null>(null);
	let pillReady = $state(false);

	function placePill() {
		const el = nav?.querySelector<HTMLElement>('.tab--active');
		if (!el) return;
		pillBox = { left: el.offsetLeft, width: el.offsetWidth };
	}

	$effect(() => {
		void tab;
		void details?.gallery.length;
		void versions?.length;
		placePill();
	});

	$effect(() => {
		if (!nav) return;
		const ro = new ResizeObserver(() => placePill());
		ro.observe(nav);
		const id = requestAnimationFrame(() => (pillReady = true));
		return () => {
			ro.disconnect();
			cancelAnimationFrame(id);
		};
	});
</script>

<nav class="tabs" bind:this={nav} style:--tab-bg={accent?.bg} style:--tab-fg={accent?.fg}>
	{#if pillBox}
		<span
			class="tabs__pill"
			class:tabs__pill--ready={pillReady}
			style:transform={`translateX(${pillBox.left}px)`}
			style:width={`${pillBox.width}px`}
			aria-hidden="true"
		></span>
	{/if}
	<button type="button" class="tab" class:tab--active={tab === 'description'} onclick={() => page.pickTab('description')}>
		{t('project.tab.description')}
	</button>
	{#if details?.gallery.length}
		<button type="button" class="tab" class:tab--active={tab === 'gallery'} onclick={() => page.pickTab('gallery')}>
			{t('project.tab.gallery')} <span class="tab__n">{details.gallery.length}</span>
		</button>
	{/if}
	<button type="button" class="tab" class:tab--active={tab === 'changelog'} onclick={() => page.pickTab('changelog')}>
		{t('project.tab.changelog')}
	</button>
	<button type="button" class="tab" class:tab--active={tab === 'versions'} onclick={() => page.pickTab('versions')}>
		{t('project.tab.versions')}{#if versions}<span class="tab__n">{versions.length}</span>{/if}
	</button>
</nav>

<style>
	.tabs {
		display: flex;
		gap: 4px;
	}

	.tabs {
		position: relative;
		align-self: flex-start;
		width: fit-content;
		max-width: 100%;
		padding: 4px;
		overflow-x: auto;
		border-radius: 999px;
		background: color-mix(in srgb, var(--tab-bg, var(--ui-accent)) 12%, var(--ui-field));
		box-shadow: var(--ui-field-shadow);
		scrollbar-width: none;
	}

	.tabs__pill {
		position: absolute;
		top: 4px;
		bottom: 4px;
		left: 0;
		border-radius: 999px;
		background-color: var(--tab-bg, var(--ui-accent));
		box-shadow: var(--ui-sticker-small);
		pointer-events: none;
	}

	.tabs__pill--ready {
		transition:
			transform 0.38s cubic-bezier(0.34, 1.32, 0.5, 1),
			width 0.38s cubic-bezier(0.34, 1.32, 0.5, 1);
	}

	.tab {
		position: relative;
		z-index: 1;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 7px 16px;
		border: 0;
		border-radius: 999px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		font-weight: 700;
		white-space: nowrap;
		cursor: pointer;
		transition: color 0.2s ease;
	}

	.tab:hover {
		color: var(--ui-text-strong);
	}

	.tab--active,
	.tab--active:hover {
		color: var(--tab-fg, var(--ui-on-accent));
	}

	.tab__n {
		color: inherit;
		font-size: 12px;
		font-weight: 600;
		opacity: 0.65;
	}

	@media (prefers-reduced-motion: reduce) {
		.tabs__pill--ready {
			transition: none;
		}
	}
</style>
