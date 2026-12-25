<script lang="ts">
	import { Sparkles, X } from '@lucide/svelte';
	import { has, t } from '#lib/i18n/index.svelte.ts';
	import Checkbox from '#lib/ui/Checkbox.svelte';
	import { clashes } from './advice.ts';
	import type { Charm } from './api.ts';
	import { MOST_LEVEL, roman, suits } from './design.ts';
	import Stepper from './Stepper.svelte';
	import type { GearStudio } from './studio.svelte.ts';

	let { studio }: { studio: GearStudio } = $props();

	let every = $state(false);

	const piece = $derived(studio.piece);
	const all = $derived(studio.kit?.charms ?? []);
	const list = $derived(piece ? all.filter((c) => every || suits(c, piece.id) || piece.charms[c.id]) : []);
	const about = (id: string) => {
		const key = `gear.ench.${id === 'sweeping' ? 'sweeping_edge' : id}`;
		return has(key) ? t(key) : '';
	};

	function warning(charm: Charm): string | null {
		if (!piece) return null;
		const level = piece.charms[charm.id];
		if (!level) return null;
		if (!suits(charm, piece.id)) return t('gear.warn.alien');
		if (level > charm.most) return t('gear.warn.level', { most: roman(charm.most) });
		const rivals = piece.id === 'enchanted_book' ? [] : clashes(charm, piece.charms);
		return rivals.length ? t('gear.warn.rival', { names: rivals.map((id) => studio.charm(id)).join(', ') }) : null;
	}
</script>

{#if piece}
	<div class="tools">
		<button type="button" class="ui-btn ui-btn--accent best" disabled={piece.id === 'enchanted_book' || !list.length} onclick={() => studio.best()}><Sparkles size={15} />{t('gear.best')}</button>
		<button type="button" class="ui-btn best" disabled={!Object.keys(piece.charms).length} onclick={() => studio.edit({ charms: {} })}><X size={15} />{t('gear.noCharms')}</button>
	</div>
	{#if studio.pieces.length > 1}<button type="button" class="ui-btn wide" onclick={() => studio.bestAll()}>{t('gear.bestAll')}</button>{/if}
	<div class="list">
		{#each list as charm (charm.id)}
			{@const level = piece.charms[charm.id] ?? 0}
			{@const warn = warning(charm)}
			<div class="charm" class:charm--on={level > 0} class:charm--bad={!!warn}>
				<button type="button" class="pick" aria-pressed={level > 0} onclick={() => studio.level(charm.id, level ? 0 : charm.most)}>
					<b class:curse={charm.curse}>{charm.name}</b>
					<span>{about(charm.id)}</span>
					{#if warn}<em>{warn}</em>{/if}
				</button>
				{#if level}<Stepper value={level} least={0} most={MOST_LEVEL} shown={roman(level)} label={t('gear.level', { name: charm.name })} onset={(n) => studio.level(charm.id, n)} />{/if}
			</div>
		{/each}
	</div>
	{#if !list.length}<p class="none">{t('gear.noneFit')}</p>{/if}
	<div class="every"><Checkbox checked={every} onchange={(next) => (every = next)}>{t('gear.every')}</Checkbox></div>
{:else}
	<p class="none">{t('gear.pickFirst')}</p>
{/if}

<style>
	.tools {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin-bottom: 8px;
	}

	.best,
	.wide {
		min-height: 36px;
		padding: 5px 9px;
		font-size: 12.5px;
		line-height: 1.2;
	}

	.best {
		flex: 1 1 0;
		min-width: min-content;
	}

	.wide {
		width: 100%;
		margin-bottom: 8px;
	}

	.list {
		display: grid;
		gap: 6px;
	}

	.charm {
		display: flex;
		align-items: center;
		gap: 6px;
		padding-right: 8px;
		border-radius: 11px;
		background: var(--ui-field);
	}

	.charm--on {
		background: var(--ui-accent-tint);
		box-shadow: inset 0 0 0 2px var(--ui-accent);
	}

	.charm--bad {
		box-shadow: inset 0 0 0 2px #f7d25a;
	}

	.pick {
		display: grid;
		flex: 1;
		gap: 2px;
		min-width: 0;
		padding: 9px 4px 9px 11px;
		border: 0;
		background: none;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 12px;
		line-height: 1.35;
		text-align: left;
		cursor: pointer;
	}

	b {
		color: var(--ui-text-strong);
		font-size: 13.5px;
	}

	.curse {
		color: var(--ui-danger);
	}

	em {
		justify-self: start;
		margin-top: 3px;
		padding: 3px 7px;
		border-radius: 6px;
		background: #f7d25a;
		color: #1a0b13;
		font-style: normal;
		font-weight: 700;
	}

	.every {
		margin: 14px 2px 4px;
		color: var(--ui-text);
		font-size: 13px;
	}

	.none {
		margin: 12px 2px;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}
</style>
