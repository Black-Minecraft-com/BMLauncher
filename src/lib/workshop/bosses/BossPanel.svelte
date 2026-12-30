<script lang="ts">
	import { Ban, Check, CloudLightning, Flame, Footprints, Moon, Trash2, Users, Wind } from '@lucide/svelte';
	import type { Component } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import { isDyed, SLOTS } from '../gear/design.ts';
	import Stepper from '../gear/Stepper.svelte';
	import ThingIcon from '../recipes/ThingIcon.svelte';
	import type { Entry, Loot } from './api.ts';
	import { BARS, GLOWS, MOST_DROP, POWERS, type Boss, type Power } from './design.ts';
	import MobFace from './MobFace.svelte';
	import type { BossStudio } from './studio.svelte.ts';

	let { studio }: { studio: BossStudio } = $props();

	type Tab = 'gear' | 'powers' | 'loot' | 'shelf';
	const ICONS: Record<Power, Component> = { dark: Moon, thunder: CloudLightning, minions: Users, stomp: Footprints, hunt: Wind, rage: Flame };
	const LEATHER = '#a06540';

	let tab = $state<Tab>('gear');
	let doomed = $state.raw<Entry | null>(null);

	const tabs = $derived((['gear', 'powers', 'loot', 'shelf'] as const).map((id) => ({ id: id as Tab, label: t(`bosses.tab.${id}`) })));
	const boss = $derived(studio.boss);
	const leather = $derived(studio.slots.map((s) => boss.gear[s]).find((p) => p && isDyed(p.id)));
</script>

{#snippet colors(list: Record<string, string>, chosen: string | null, what: string, onpick: (id: string) => void)}
	<div class="colors">
		{#each Object.entries(list) as [id, hex] (id)}
			{@const label = `${what}: ${t(`bosses.color.${id}`)}`}
			<button type="button" class="color" class:color--on={chosen === id} style:--dye={hex} aria-label={label} aria-pressed={chosen === id} use:tip={{ text: t(`bosses.color.${id}`), side: 'top' }} onclick={() => onpick(id)}>
				{#if chosen === id}<Check size={16} strokeWidth={3.5} />{/if}
			</button>
		{/each}
	</div>
{/snippet}

{#snippet tile(made: Boss, name: string, on: boolean, onpick: () => void)}
	{@const mob = studio.kit?.mobs[made.mob]}
	<button type="button" class="tile" class:tile--on={on} onclick={onpick}>
		<span class="tile__face">{#if mob}<MobFace id={made.mob} skin={mob.skin} size={48} />{:else}?{/if}</span>
		<span class="tile__name">{name}</span>
	</button>
{/snippet}

{#snippet prize(thing: Loot, on: boolean, onpick: () => void)}
	<button type="button" class="item" class:item--on={on} aria-label={thing.name} aria-pressed={on} use:tip={{ text: thing.name, side: 'top' }} onclick={onpick}><img src={thing.icon} alt="" draggable="false" /></button>
{/snippet}

<section class="panel">
	<Segments items={tabs} value={tab} label={t('bosses.tabs')} onpick={(next) => (tab = next)} />
	<div class="scroll">
		{#if tab === 'gear'}
			{#if studio.slots.length}
				<div class="slots" role="group" aria-label={t('bosses.tab.gear')}>
					{#each studio.slots as slot (slot)}
						{@const piece = studio.worn[slot]}
						<button type="button" class="slot" class:slot--on={studio.at === slot} aria-label={t(`gear.slot.${slot}`)} aria-pressed={studio.at === slot} use:tip={{ text: t(`gear.slot.${slot}`), side: 'top' }} onclick={() => (studio.slot = slot)}>
							{#if piece}<ThingIcon {studio} id={piece.id + (piece.dye ?? '')} />{/if}
						</button>
					{/each}
				</div>
				<h3>{t(`gear.slot.${studio.at}`)}</h3>
				<div class="items">
					<button type="button" class="item" class:item--on={!studio.worn[studio.at]} aria-label={t('bosses.nothing')} use:tip={{ text: t('bosses.nothing'), side: 'top' }} onclick={() => studio.put(null)}><Ban size={20} /></button>
					{#each studio.choices as thing (thing.id)}
						{@const on = studio.worn[studio.at]?.id === thing.id}
						<button type="button" class="item" class:item--on={on} aria-label={thing.name} aria-pressed={on} use:tip={{ text: thing.name, side: 'top' }} onclick={() => studio.put(thing.id)}><ThingIcon {studio} id={thing.id} /></button>
					{/each}
				</div>
				<div class="flags">
					<Switch checked={studio.enchanted} onchange={(on) => studio.enchant(on)}>{t('bosses.enchant')}</Switch>
					{#if leather}
						<label class="dye"><input type="color" value={leather.dye ?? LEATHER} onchange={(e) => studio.dye(e.currentTarget.value)} />{t('bosses.dye')}</label>
					{/if}
				</div>
				{#if studio.kits.length}
					<h3>{t('bosses.kits')}</h3>
					<div class="kits">
						{#each studio.kits as { id, kit } (id)}
							<button type="button" class="kit" aria-label={t('bosses.wearKit')} use:tip={{ text: t('bosses.wearKit'), side: 'top' }} onclick={() => studio.wearKit(kit)}>
								{#each SLOTS.flatMap((s) => kit[s] ?? []).filter((p) => studio.things.has(p.id)).slice(0, 6) as piece, i (i)}<span><ThingIcon {studio} id={piece.id + (isDyed(piece.id) ? (piece.dye ?? '') : '')} /></span>{/each}
							</button>
						{/each}
					</div>
				{/if}
			{:else}
				<p>{t('bosses.bare', { name: studio.kit!.mobs[studio.mob.id].name })}</p>
			{/if}
			<h3>{t('bosses.bar')}</h3>
			{@render colors(BARS, boss.bar, t('bosses.bar'), (id) => studio.bar(id))}
			<h3>{t('bosses.glow')}</h3>
			{@render colors(GLOWS, boss.glow, t('bosses.glow'), (id) => studio.change({ glow: boss.glow === id ? null : id }, 'glow'))}
		{:else if tab === 'powers'}
			<div class="powers">
				{#each POWERS as id (id)}
					{@const Icon = ICONS[id]}
					{@const on = boss.powers.includes(id)}
					<button type="button" class="power" class:power--on={on} aria-pressed={on} onclick={() => studio.power(id, !on)}>
						<span class="power__icon"><Icon size={21} /></span>
						<span class="power__text"><b>{t(`bosses.power.${id}`)}</b><span>{t(`bosses.power.${id}.about`)}</span></span>
						{#if on}<Check size={19} strokeWidth={3.5} />{/if}
					</button>
				{/each}
			</div>
		{:else if tab === 'loot'}
			<div class="items">
				{#each studio.kit!.loot as thing (thing.id)}{@render prize(thing, studio.drops.some((d) => d.id === thing.id), () => studio.drop(thing.id))}{/each}
			</div>
			{#if studio.drops.length}
				<ul>
					{#each studio.drops as drop (drop.id)}
						{@const thing = studio.loot.get(drop.id)!}
						<li><img src={thing.icon} alt="" draggable="false" /><span>{thing.name}</span><Stepper value={drop.count} most={MOST_DROP} label={thing.name} onset={(n) => studio.count(drop.id, n)} /></li>
					{/each}
				</ul>
			{/if}
			{#if studio.slots.length}
				<div class="flags"><Switch checked={boss.dropsGear} onchange={(on) => studio.change({ dropsGear: on }, 'drops')}>{t('bosses.dropsGear')}</Switch></div>
			{/if}
			<h3>{t('bosses.altar')}</h3>
			<p class="hint">{t('bosses.altarHint', { block: studio.kit!.altar?.name ?? '' })}</p>
			<div class="items">
				{#each studio.kit!.loot as thing (thing.id)}{@render prize(thing, studio.altar?.id === thing.id, () => studio.change({ altar: thing.id }, 'altar'))}{/each}
			</div>
		{:else}
			{#if studio.shelf.length}
				<h3>{t('bosses.mineAll')}</h3>
				<div class="grid">
					{#each studio.shelf as entry (entry.id)}
						<div class="own">
							{@render tile(entry.boss, entry.name, entry.id === studio.savedId, () => studio.resume(entry))}
							<button type="button" class="bin" aria-label={t('bosses.forget')} use:tip={{ text: t('ink.forgetYes'), side: 'top' }} onclick={() => (doomed = entry)}><Trash2 size={14} /></button>
						</div>
					{/each}
				</div>
			{/if}
			<h3>{t('bosses.readyAll')}</h3>
			<div class="grid">
				{#each studio.presets as { id, boss: made } (id)}{@render tile(made, t(`bosses.ready.${id}`), false, () => studio.take(id, made))}{/each}
			</div>
		{/if}
	</div>
</section>

{#if doomed}
	{@const { id } = doomed}
	<ConfirmDelete
		title={t('bosses.forget')}
		text={t('bosses.forgetText')}
		confirmLabel={t('ink.forgetYes')}
		onclose={() => (doomed = null)}
		onconfirm={() => {
			doomed = null;
			void studio.forget(id);
		}}
	/>
{/if}

<style>
	.panel {
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
	}

	.panel > :global(.segments > button) {
		flex: 1;
		justify-content: center;
		padding-inline: 6px;
	}

	.scroll {
		min-height: 0;
		overflow: hidden auto;
		margin: 0 -4px;
		padding: 2px 4px 4px;
	}

	h3 {
		margin: 17px 2px 9px;
		color: var(--ui-text-strong);
		font: 800 14px/1.3 var(--ui-head);
	}

	h3:first-child {
		margin-top: 2px;
	}

	p {
		margin: 4px 2px 12px;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	.hint {
		margin-top: 0;
	}

	.slots {
		display: grid;
		grid-template-columns: repeat(6, minmax(0, 1fr));
		gap: 6px;
	}

	.slot,
	.item {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 46px;
		padding: 6px;
		border: 0;
		border-radius: 10px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		cursor: pointer;
	}

	.slot > :global(.icon),
	.item > :global(.icon) {
		max-width: 34px;
	}

	.items {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(46px, 1fr));
		gap: 5px;
	}

	.item img,
	li img {
		width: 32px;
		height: 32px;
		object-fit: cover;
		object-position: top;
		image-rendering: pixelated;
	}

	.slot:hover,
	.item:hover,
	.kit:hover,
	.power:hover {
		background: color-mix(in srgb, var(--ui-accent) 18%, var(--ui-field));
	}

	.slot--on,
	.slot--on:hover,
	.item--on,
	.item--on:hover,
	.power--on,
	.power--on:hover {
		background: color-mix(in srgb, var(--ui-accent) 34%, var(--ui-field));
		color: var(--ui-text-strong);
	}

	.slot--on,
	.item--on {
		outline: 3px solid var(--ui-accent);
		outline-offset: -1px;
	}

	.flags {
		display: grid;
		gap: 10px;
		margin-top: 14px;
	}

	.dye {
		display: flex;
		align-items: center;
		gap: 10px;
		width: fit-content;
		color: var(--ui-text);
		font-size: 14px;
		cursor: pointer;
	}

	.dye input {
		width: 42px;
		height: 30px;
		padding: 0;
		border: 0;
		border-radius: 8px;
		background: none;
		cursor: pointer;
	}

	.dye input::-webkit-color-swatch-wrapper {
		padding: 0;
	}

	.dye input::-webkit-color-swatch {
		border: 0;
		border-radius: 8px;
	}

	.kits {
		display: grid;
		gap: 6px;
	}

	.kit {
		display: grid;
		grid-template-columns: repeat(6, 32px);
		gap: 8px;
		min-height: 44px;
		align-items: center;
		padding: 5px 9px;
		border: 0;
		border-radius: 10px;
		background: var(--ui-field);
		cursor: pointer;
	}

	.colors {
		display: grid;
		grid-template-columns: repeat(8, minmax(0, 1fr));
		gap: 6px;
	}

	.color {
		display: flex;
		align-items: center;
		justify-content: center;
		aspect-ratio: 1;
		padding: 0;
		border: 0;
		border-radius: 9px;
		background: var(--dye);
		color: #1a0b13;
		cursor: pointer;
	}

	.color--on {
		outline: 3px solid var(--ui-accent);
		outline-offset: 1px;
	}

	.powers {
		display: grid;
		gap: 7px;
	}

	.power {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 10px 12px 10px 10px;
		border: 0;
		border-radius: 13px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font: inherit;
		text-align: left;
		cursor: pointer;
	}

	.power :global(svg) {
		flex-shrink: 0;
	}

	.power__icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		flex-shrink: 0;
		border-radius: 10px;
		background: #141a30;
		color: #ffe14b;
	}

	.power__text {
		display: grid;
		flex: 1;
		gap: 2px;
		font-size: 12.5px;
		line-height: 1.4;
	}

	.power__text b {
		color: var(--ui-text-strong);
		font-size: 14px;
	}

	ul {
		display: grid;
		gap: 6px;
		margin: 12px 0 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 5px 7px 5px 9px;
		border-radius: 11px;
		background: var(--ui-field);
		color: var(--ui-text);
		font-size: 13px;
		font-weight: 650;
	}

	li img {
		width: 28px;
		height: 28px;
		flex-shrink: 0;
	}

	li span {
		flex: 1;
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 10px;
	}

	.own {
		position: relative;
	}

	.tile {
		display: flex;
		flex-direction: column;
		gap: 6px;
		width: 100%;
		padding: 0;
		border: 0;
		background: none;
		color: var(--ui-text-soft);
		font: inherit;
		cursor: pointer;
	}

	.tile__face {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 78px;
		border-radius: 11px;
		background: #141a30;
	}

	.tile--on .tile__face {
		outline: 3px solid var(--ui-accent);
	}

	.tile__name {
		font-size: 12px;
		font-weight: 650;
		line-height: 1.3;
		text-align: center;
		overflow-wrap: anywhere;
	}

	.tile:hover .tile__name {
		color: var(--ui-text-strong);
	}

	.bin {
		position: absolute;
		top: 5px;
		right: 5px;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		padding: 0;
		border: 0;
		border-radius: 8px;
		background: rgb(0 0 0 / 55%);
		color: #ffffff;
		opacity: 0;
		cursor: pointer;
	}

	.own:hover .bin,
	.bin:focus-visible {
		opacity: 1;
	}
</style>
