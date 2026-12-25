<script lang="ts">
	import { TriangleAlert } from '@lucide/svelte';
	import { has, t } from '#lib/i18n/index.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';
	import ThingIcon from '../recipes/ThingIcon.svelte';
	import { honest } from './advice.ts';
	import type { Stack } from './anvil.ts';
	import { BOOK, roman, SLOTS, type Snag } from './design.ts';
	import { iconOf, type GearStudio } from './studio.svelte.ts';

	let { studio }: { studio: GearStudio } = $props();

	const kit = $derived(studio.kit!);
	const piece = $derived(studio.piece);
	const way = $derived(piece && honest(kit, piece));
	const upgraded = $derived(!!piece && piece.id.startsWith('netherite_') && studio.things.has(piece.id.replace('netherite_', 'diamond_')));
	const reasons = $derived([...new Set(studio.snags.map(reason))]);
	const sources = $derived(way ? [...new Set(way.charms.map((c) => c.source))] : []);
	const place = $derived(way?.pattern && has(`gear.where.${way.pattern.id}`) ? t(`gear.where.${way.pattern.id}`) : null);

	function reason(snag: Snag): string {
		if (snag.kind === 'level') return t('gear.why.level', { name: studio.charm(snag.charm), most: roman(kit.charms.find((c) => c.id === snag.charm)?.most ?? 1) });
		if (snag.kind === 'rival') return t('gear.why.rival', { name: studio.charm(snag.charm), other: studio.charm(snag.with!) });
		if (snag.kind === 'alien') return t('gear.why.alien', { name: studio.charm(snag.charm) });
		return t(`gear.why.${snag.kind}`);
	}

	const named = (id: string, level: number) => (kit.charms.find((c) => c.id === id)?.most === 1 ? studio.charm(id) : `${studio.charm(id)} ${roman(level)}`);
	const listed = (stack: Stack) => stack.books.map((b) => named(b.id, b.level)).join(', ');
</script>

{#snippet stacked(stack: Stack)}
	<span class="stack" use:tip={{ text: listed(stack) || studio.name(piece!.id), side: 'top' }}>
		<span class="icon"><ThingIcon {studio} id={stack.base ? iconOf(piece!) : BOOK} /></span>
		<span class="names">{stack.base ? studio.name(piece!.id) : listed(stack)}{#if stack.base && stack.books.length}<small>{listed(stack)}</small>{/if}</span>
	</span>
{/snippet}

<div class="which" role="group" aria-label={t('gear.slots')}>
	{#each SLOTS as slot (slot)}
		{@const own = studio.dressed[slot]}
		{#if own}<button type="button" class="one" class:one--on={slot === studio.slot} aria-pressed={slot === studio.slot} aria-label={studio.name(own.id)} use:tip={{ text: studio.name(own.id), side: 'top' }} onclick={() => (studio.slot = slot)}><ThingIcon {studio} id={iconOf(own)} /></button>{/if}
	{/each}
</div>

{#if piece && way}
	{#if reasons.length}
		<div class="warn">
			<TriangleAlert size={18} />
			<div><b>{t('gear.why')}</b><ul>{#each reasons as text (text)}<li>{text}</li>{/each}</ul></div>
		</div>
	{/if}

	{#if upgraded}
		<h3>{t('gear.path.netherite')}</h3>
		<p>{t(kit.trims.patterns.length ? 'gear.path.netheriteNew' : 'gear.path.netheriteOld')}</p>
	{/if}

	{#if way.dye}
		<h3>{t('gear.dye')}</h3>
		<p>{t('gear.path.dye')}</p>
	{/if}

	{#if way.pattern && way.material}
		<h3>{t('gear.trim')}</h3>
		<div class="step">
			{#if way.pattern.item}<span class="stack"><span class="icon"><ThingIcon {studio} id={way.pattern.item} /></span><span class="names">{way.pattern.name}</span></span><i>+</i>{/if}
			<span class="stack"><span class="icon"><ThingIcon {studio} id={iconOf(piece)} /></span><span class="names">{studio.name(piece.id)}</span></span><i>+</i>
			<span class="stack">{#if way.material.item}<span class="icon"><ThingIcon {studio} id={way.material.item} /></span>{/if}<span class="names">{way.material.item ? studio.name(way.material.item) : way.material.name}</span></span>
		</div>
		<p>{t('gear.path.trim')}{#if place}{' '}{t('gear.path.where', { place })}{/if}</p>
	{/if}

	{#if way.charms.length}
		<h3>{t('gear.path.charms')}</h3>
		<ul class="sources">
			{#each sources as source (source)}
				<li><b>{way.charms.filter((c) => c.source === source).map((c) => named(c.charm.id, c.level)).join(', ')}</b><br />{t(`gear.path.from.${source}`)}</li>
			{/each}
		</ul>
		{#if way.plan?.steps.length}
			<h3>{t('gear.path.anvil')}</h3>
			<p>{t('gear.path.anvilHint')}</p>
			<ol>
				{#each way.plan.steps as { left, right, cost }, i (i)}
					<li><span class="step">{@render stacked(left)}<i>+</i>{@render stacked(right)}<em>{t('gear.path.cost', { n: cost })}</em></span></li>
				{/each}
			</ol>
			<p class="total">{t('gear.path.total', { n: way.plan.levels })}</p>
		{:else if !way.plan}
			<p>{t('gear.path.tooDear')}</p>
		{/if}
	{/if}

	{#if way.name}
		<h3>{t('gear.name')}</h3>
		<p>{t(way.charms.length && way.plan?.steps.length ? 'gear.path.nameToo' : 'gear.path.name')}</p>
	{/if}

	{#if !reasons.length && !upgraded && !way.dye && !way.pattern && !way.charms.length && !way.name}<p>{t('gear.path.plain')}</p>{/if}
{:else}
	<p>{t('gear.path.pick')}</p>
{/if}

<style>
	.which {
		display: flex;
		flex-wrap: wrap;
		gap: 7px;
		margin-bottom: 14px;
	}

	.one {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 48px;
		height: 48px;
		padding: 7px;
		border: 0;
		border-radius: 11px;
		background: var(--ui-field);
		cursor: pointer;
	}

	.one--on {
		background: var(--ui-accent-tint);
		box-shadow: inset 0 0 0 2.5px var(--ui-accent);
	}

	h3 {
		margin: 18px 0 8px;
		color: var(--ui-text-strong);
		font: 800 15px/1.3 var(--ui-head);
	}

	p,
	li {
		color: var(--ui-text);
		font-size: 14px;
		line-height: 1.5;
	}

	p {
		margin: 8px 0 0;
	}

	ul,
	ol {
		display: grid;
		gap: 9px;
		margin: 8px 0 0;
		padding-left: 22px;
	}

	.sources b {
		color: var(--ui-text-strong);
	}

	.step {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 7px 10px;
	}

	.stack {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		max-width: 230px;
		padding: 6px 11px 6px 8px;
		border-radius: 10px;
		background: var(--ui-field);
	}

	.icon {
		width: 26px;
		flex-shrink: 0;
	}

	.names {
		color: var(--ui-text-strong);
		font-size: 12.5px;
		font-weight: 700;
		line-height: 1.3;
	}

	small {
		display: block;
		color: var(--ui-text-soft);
		font-size: 11.5px;
		font-weight: 600;
	}

	i {
		color: var(--ui-text-soft);
		font: 800 16px/1 var(--ui-head);
	}

	em {
		padding: 3px 8px;
		border-radius: 7px;
		background: var(--ui-ink);
		color: #c6ff3d;
		font-size: 12px;
		font-style: normal;
		font-weight: 800;
	}

	.total {
		color: var(--ui-text-strong);
		font-weight: 700;
	}

	.warn {
		display: flex;
		gap: 11px;
		padding: 13px 16px;
		border-radius: 13px;
		background: #f7d25a;
		color: #1a0b13;
	}

	.warn :global(svg) {
		flex-shrink: 0;
		margin-top: 2px;
	}

	.warn b {
		font-size: 14px;
	}

	.warn ul {
		gap: 3px;
		margin-top: 4px;
		padding-left: 18px;
	}

	.warn li {
		color: inherit;
		font-size: 13.5px;
		font-weight: 600;
	}
</style>
