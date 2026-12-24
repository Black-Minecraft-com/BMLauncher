<script lang="ts">
	import { tick } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PinnedTabs from '../PinnedTabs.svelte';
	import SkinHead from '../SkinHead.svelte';
	import { KINDS, popular, type Kind } from './popular.svelte.ts';

	const TINTS: Record<Kind | 'all', string> = {
		all: '#ec7fab',
		girls: '#f08cc0',
		boys: '#5b9df0',
		black: '#6b6f80',
		white: '#cfd6e6',
		cute: '#f5b36b',
		animals: '#9ac765',
		anime: '#b48cf0',
		heroes: '#e8615a',
		monsters: '#4fb58a',
		funny: '#f2cf4a',
		winter: '#6cc8e8'
	};

	const ALL = ['all', ...KINDS] as const;

	const tabs = $derived(ALL.map((kind) => ({ id: kind, name: t(`skins.popular.${kind}`), tint: TINTS[kind] })));

	function jump(kind: Kind | 'all', top: number) {
		popular.kind = kind;
		void tick().then(() => frame?.closest<HTMLElement>('.lists')?.scrollTo({ top }));
	}

	let frame = $state<HTMLElement | null>(null);
</script>

<div class="frame" bind:this={frame}>
	<div class="kinds" role="group" aria-label={t('skins.popular.title')}>
		{#each ALL as kind (kind)}
			{@const face = popular.face(kind)}
			<button type="button" class="kind" class:kind--active={popular.kind === kind} style:--tint={TINTS[kind]} aria-pressed={popular.kind === kind} onclick={() => (popular.kind = kind)}>
				{#if face}<SkinHead url={face} size={26} radius={6} />{/if}
				<span class="kind__name">{t(`skins.popular.${kind}`)}</span>
			</button>
		{/each}
	</div>
</div>

<PinnedTabs {tabs} active={popular.kind} label={t('skins.popular.title')} gap={12} onpick={jump}>
	{#snippet picture(kind)}
		{@const face = popular.face(kind)}
		{#if face}<SkinHead url={face} size={22} radius={5} />{/if}
	{/snippet}
</PinnedTabs>

<style>
	.frame {
		container-type: inline-size;
		padding: 4px 0 6px;
	}

	.kinds {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 8px;
		padding: 4px 6px 0;
	}

	@container (min-width: 560px) {
		.kinds {
			grid-template-columns: repeat(4, minmax(0, 1fr));
		}
	}

	@container (min-width: 820px) {
		.kinds {
			grid-template-columns: repeat(6, minmax(0, 1fr));
		}
	}

	.kind {
		display: flex;
		align-items: center;
		gap: 9px;
		min-width: 0;
		min-height: 42px;
		padding: 7px 10px;
		border: 0;
		border-radius: var(--ui-radius-lg);
		background: linear-gradient(180deg, color-mix(in srgb, var(--tint) 32%, var(--ui-surface)), color-mix(in srgb, var(--tint) 12%, var(--ui-surface)));
		box-shadow: var(--ui-glass);
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		font-weight: 600;
		cursor: pointer;
		transition:
			color 0.15s ease,
			transform 0.2s cubic-bezier(0.2, 0.8, 0.2, 1);
	}

	.kind:hover {
		color: var(--ui-text-strong);
		transform: translateY(-2px);
	}

	.kind:focus-visible {
		outline: 2px solid var(--ui-accent);
		outline-offset: 2px;
	}

	.kind--active,
	.kind--active:hover {
		background: linear-gradient(180deg, color-mix(in srgb, var(--tint) 58%, var(--ui-surface)), color-mix(in srgb, var(--tint) 32%, var(--ui-surface)));
		box-shadow: inset 0 0 0 2px var(--tint);
		color: var(--ui-text-strong);
	}

	.kind__name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
