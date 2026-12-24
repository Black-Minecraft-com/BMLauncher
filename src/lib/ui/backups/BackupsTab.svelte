<script lang="ts">
	import { Boxes, Globe } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Segments from '../Segments.svelte';
	import FullBackups from './FullBackups.svelte';
	import WorldCopies from './WorldCopies.svelte';

	type View = 'worlds' | 'full';

	let { rowId, label }: { rowId: string; label: string } = $props();

	const panel = $props.id();
	let view = $state<View>('worlds');
	let fullSeen = $state(false);

	const views = $derived([
		{ id: 'worlds' as View, label: t('instance.tab.worlds'), icon: Globe },
		{ id: 'full' as View, label: t('backups.view.full'), icon: Boxes }
	]);

	function pick(next: View) {
		view = next;
		if (next === 'full') fullSeen = true;
	}
</script>

<div class="tab">
	<header class="head">
		<Segments items={views} value={view} label={t('instance.tab.backups')} {panel} onpick={pick} />
		<p class="head__about">{view === 'worlds' ? t('backups.view.worldsHint') : t('backups.view.fullHint')}</p>
	</header>

	<div class="panel" id={panel} role="tabpanel">
		<div class="view" class:view--off={view !== 'worlds'}><WorldCopies {rowId} /></div>
		{#if fullSeen}
			<div class="view" class:view--off={view !== 'full'}><FullBackups {rowId} {label} /></div>
		{/if}
	</div>
</div>

<style>
	.tab,
	.panel {
		display: flex;
		flex: 1;
		flex-direction: column;
		min-height: 0;
	}

	.tab {
		gap: 10px;
	}

	.head {
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 14px;
	}

	.head__about {
		flex: 1 1 300px;
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}

	.view {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		padding: 2px 6px 2px 2px;
		overflow-y: auto;
	}

	.view > :global(*) {
		flex-shrink: 0;
	}

	.view--off {
		display: none;
	}
</style>
