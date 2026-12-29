<script lang="ts">
	import { Hammer, SquareTerminal } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import { CHAT_MOST, pastedIn, type Place } from '../banners/command.ts';
	import CopyLine from '../CopyLine.svelte';
	import Stepper from '../gear/Stepper.svelte';
	import BurstIcon from './BurstIcon.svelte';
	import { giveFirework } from './command.ts';
	import { craftNeeds, craftSteps, type Need } from './craft.ts';
	import type { FireworkStudio } from './studio.svelte.ts';

	let { studio, onclose }: { studio: FireworkStudio; onclose: () => void } = $props();

	type Way = 'command' | 'craft';

	const PLACE_KEY = 'banners-place';

	let way = $state<Way>('command');
	let place = $state<Place>(localStorage.getItem(PLACE_KEY) === 'server' ? 'server' : 'world');
	let count = $state(16);

	const kit = $derived(studio.kit!);
	const firework = $derived(studio.firework);
	const command = $derived(pastedIn(place, giveFirework(kit.format, firework, count)));
	const block = $derived(pastedIn(place, `/give @p ${kit.format === 'numeric' ? 'minecraft:' : ''}command_block`));
	const ways = $derived([
		{ id: 'command' as Way, label: t('banners.way.command'), icon: SquareTerminal },
		{ id: 'craft' as Way, label: t('fireworks.way.craft'), icon: Hammer }
	]);
	const places = $derived([
		{ id: 'world' as Place, label: t('banners.place.world') },
		{ id: 'server' as Place, label: t('banners.place.server') }
	]);
	const known = (need: Need) => (need.dye ? kit.dyes : kit.things)[need.id];

	function goTo(next: Place) {
		place = next;
		localStorage.setItem(PLACE_KEY, next);
	}
</script>

{#snippet thing(need: Need)}
	{@const { name, icon } = known(need) ?? { name: null, icon: null }}
	<li class="thing">{#if icon}<img src={icon} alt="" draggable="false" />{/if}{name ?? need.id}{need.count > 1 ? ` × ${need.count}` : ''}</li>
{/snippet}

<Modal title={t('banners.take')} wide {onclose}>
	<div class="bar"><Segments items={ways} value={way} label={t('banners.take')} onpick={(next) => (way = next)} /></div>
	{#if way === 'command'}
		<div class="place"><span>{t('banners.place')}</span><Segments items={places} value={place} label={t('banners.place')} onpick={goTo} /></div>
		<div class="place"><span>{t('gear.count')}</span><Stepper value={count} most={64} label={t('gear.count')} onset={(next) => (count = next)} /></div>
		<CopyLine text={command} />
		<ol class="how">
			<li>{t(place === 'server' ? 'banners.command.op' : 'banners.command.cheats')}</li>
			{#if command.length > CHAT_MOST}
				<li>{t('banners.command.long', { n: command.length, most: CHAT_MOST })}<div class="more"><CopyLine text={block} /></div></li>
				<li>{t('banners.command.block')}{#if place === 'server'}{' '}{t('banners.command.blockOff')}{/if}</li>
			{:else}
				<li>{t('banners.command.chat')}</li>
				<li>{t('banners.command.enter')}</li>
			{/if}
		</ol>
		{#if place === 'server'}<p class="note">{t('banners.command.plugins')}</p>{/if}
		<p class="note">{t('banners.command.version', { version: kit.version })}</p>
	{:else}
		<h3>{t('banners.loom.need')}</h3>
		<ul class="things">{#each craftNeeds(firework) as need (`${need.dye} ${need.id}`)}{@render thing(need)}{/each}</ul>
		<h3>{t('banners.loom.steps')}</h3>
		<ol class="steps">
			{#each craftSteps(firework) as step, i (i)}
				<li>
					<b>{t(`fireworks.step.${step.kind}`, { n: step.burst + 1 })}</b>
					<ul class="things">
						{#if step.kind === 'fade'}<li class="thing"><span class="star"><BurstIcon shape={firework.bursts[step.burst].shape} colors={firework.bursts[step.burst].colors} /></span>{t('fireworks.starN', { n: step.burst + 1 })}</li>{/if}
						{#each step.cells as need (`${need.dye} ${need.id}`)}{@render thing(need)}{/each}
						{#if step.kind === 'rocket'}
							{#each firework.bursts as b, n (n)}<li class="thing"><span class="star"><BurstIcon shape={b.shape} colors={b.colors} /></span>{t('fireworks.starN', { n: n + 1 })}</li>{/each}
						{/if}
					</ul>
				</li>
			{/each}
		</ol>
		<p class="note">{t('fireworks.craft.any')}</p>
	{/if}
</Modal>

<style>
	.bar {
		margin-bottom: 16px;
	}

	.place {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		margin-bottom: 12px;
		color: var(--ui-text-strong);
		font-size: 14px;
		font-weight: 700;
	}

	.how {
		display: grid;
		gap: 9px;
		margin: 16px 0 0;
		padding-left: 22px;
		color: var(--ui-text);
		font-size: 14px;
		line-height: 1.5;
	}

	.more {
		margin-top: 9px;
	}

	.note {
		margin: 14px 0 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	h3 {
		margin: 18px 0 9px;
		color: var(--ui-text-strong);
		font: 800 16px/1.3 var(--ui-head);
	}

	.bar + h3 {
		margin-top: 0;
	}

	.things {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.thing {
		display: flex;
		align-items: center;
		gap: 7px;
		padding: 5px 11px 5px 7px;
		border-radius: 9px;
		background: var(--ui-chip);
		color: var(--ui-text);
		font-size: 13px;
		font-weight: 600;
	}

	.thing img {
		width: 24px;
		height: 24px;
		object-fit: contain;
		image-rendering: pixelated;
	}

	.star {
		width: 20px;
		padding: 2px;
		border-radius: 5px;
		background: #141a30;
	}

	.steps {
		display: grid;
		gap: 10px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.steps > li {
		display: grid;
		gap: 9px;
		padding: 12px;
		border-radius: 13px;
		background: var(--ui-field);
	}

	b {
		color: var(--ui-text-strong);
		font-size: 14px;
	}
</style>
