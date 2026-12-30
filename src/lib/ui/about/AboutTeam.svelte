<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import AboutBlock from './AboutBlock.svelte';
	import Pixel from './Pixel.svelte';
	import { FLOW_KINDS } from './team.ts';
	import type { TeamBoard } from './teamBoard.svelte.ts';
	import TeamFlows from './TeamFlows.svelte';
	import TeamMember from './TeamMember.svelte';

	let { board }: { board: TeamBoard } = $props();

	const orbit = $derived(board.orbit);
	const core = $derived(board.core);
	const ROOM_ABOVE = 130;
</script>

<AboutBlock title={t('about.team')}>
	<PixelSays>{t('about.flow.pixel')}</PixelSays>
	<div class="orbit" class:orbit--busy={orbit.dragging} bind:clientWidth={board.width} bind:clientHeight={board.height}>
		{#if core}
			<TeamFlows flows={board.flows} width={board.width} height={board.height} />
			<div
				class="orbit__core"
				class:orbit__core--drag={orbit.dragging === 'core'}
				style:left="{core.x}px"
				style:top="{core.y}px"
				role="presentation"
				onpointerdown={(e) => orbit.down('core', e)}
				onpointermove={(e) => orbit.move(e)}
				onpointerup={() => orbit.up()}
				onpointercancel={() => orbit.up()}
			>
				<span class="say" class:say--below={core.y < ROOM_ABOVE}>{t('about.core.say')}</span>
				<Pixel size={84} follow />
				<span class="orbit__label">{t('about.core')}</span>
			</div>
			{#each board.spots as s (s.m.id)}
				<TeamMember {s} {orbit} />
			{/each}
		{/if}
	</div>
	<div class="legend">
		{#each FLOW_KINDS as k (k.kind)}
			<span class="legend__item"><i class="legend__spark legend__spark--{k.kind}"></i>{t(k.label)}</span>
		{/each}
		<span class="legend__item legend__item--back"><i class="legend__ping"></i>{t('about.flow.back')}</span>
	</div>
</AboutBlock>

<style>
	.orbit {
		position: relative;
		height: 480px;
		border-radius: calc(var(--ui-radius) + 6px);
		background: var(--ui-surface);
		box-shadow: var(--ui-glass);
		overflow: hidden;
	}

	.legend {
		display: flex;
		flex-wrap: wrap;
		gap: 8px 18px;
		margin-top: 12px;
		color: var(--ui-text-muted);
		font-size: 12px;
		font-weight: 600;
	}

	.legend__item {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.legend__spark {
		width: 9px;
		height: 9px;
		border-radius: 2px;
		background: rgb(var(--c));
		box-shadow: 0 0 8px 1px rgb(var(--c) / 0.6);
	}

	.legend__spark--code {
		--c: var(--flow-code);
	}

	.legend__spark--purr {
		--c: var(--flow-purr);
		width: 10px;
		height: 10px;
		border-radius: 50%;
	}

	.legend__spark--bugs {
		--c: var(--flow-bugs);
	}

	.legend__ping {
		width: 4px;
		height: 4px;
		border-radius: 50%;
		background: var(--ui-text-strong);
		box-shadow: 0 0 6px var(--ui-text-strong);
		opacity: 0.85;
	}

	.orbit__core {
		position: absolute;
		left: 50%;
		top: 50%;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 4px;
		transform: translate(-50%, -42px);
		cursor: grab;
		touch-action: none;
		user-select: none;
		z-index: 1;
	}

	.orbit--busy,
	.orbit__core--drag {
		cursor: grabbing;
	}

	.say {
		position: absolute;
		bottom: calc(100% + 12px);
		left: 50%;
		width: max-content;
		max-width: 168px;
		padding: 8px 13px;
		border-radius: 13px;
		background: var(--ui-accent);
		box-shadow: 3px 3px 0 var(--ui-ink);
		color: var(--ui-on-accent);
		font-size: 13px;
		font-weight: 800;
		line-height: 1.3;
		text-align: center;
		text-wrap: balance;
		transform: translateX(-50%) rotate(-3deg);
		pointer-events: none;
	}

	.say::after {
		content: '';
		position: absolute;
		top: calc(100% - 1px);
		left: 50%;
		width: 14px;
		height: 9px;
		background: var(--ui-accent);
		clip-path: polygon(0 0, 100% 0, 35% 100%);
	}

	.say--below {
		top: calc(100% + 10px);
		bottom: auto;
	}

	.say--below::after {
		top: auto;
		bottom: calc(100% - 1px);
		clip-path: polygon(35% 0, 100% 100%, 0 100%);
	}

	:global(:root.ui-straight) .say {
		transform: translateX(-50%);
	}

	.orbit__label {
		color: var(--ui-text-muted);
		font-size: 12px;
		font-weight: 600;
	}
</style>
