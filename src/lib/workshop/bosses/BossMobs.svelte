<script lang="ts">
	import { i18n, t } from '#lib/i18n/index.svelte.ts';
	import Slider from '#lib/ui/Slider.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import { LEAST_SIZE, LEAST_SPEED, MOST_HEALTH, MOST_HIT, MOST_LIVES, MOST_SIZE, MOST_SPEED } from './design.ts';
	import MobFace from './MobFace.svelte';
	import type { BossStudio } from './studio.svelte.ts';

	let { studio }: { studio: BossStudio } = $props();

	const HEALTH = [10, 20, 30, 40, 60, 80, 100, 120, 140, 160, 200, 240, 260, 300, 350, 400, 450, 500, 550, 600, 700, 800, 900, 1000, MOST_HEALTH];

	const boss = $derived(studio.boss);
	const spot = $derived(Math.max(0, HEALTH.findLastIndex((x) => x <= boss.health)));
	const plain = (x: number) => x.toLocaleString(i18n.locale, { maximumFractionDigits: 1 });
	const rest = () => studio.rest();
</script>

{#snippet line(label: string, text: string)}
	<div class="line"><span>{label}</span><b>{text}</b></div>
{/snippet}

<section class="side">
	<div class="mobs">
		{#each studio.mobs as mob (mob.id)}
			{@const { name, skin } = studio.kit!.mobs[mob.id]}
			{@const on = studio.mob.id === mob.id}
			<button type="button" class="mob" class:mob--on={on} aria-label={name} aria-pressed={on} use:tip={{ text: name, side: 'top' }} onclick={() => studio.become(mob.id)}><MobFace id={mob.id} {skin} size={34} /></button>
		{/each}
	</div>

	{@render line(t('bosses.size'), t('bosses.times', { n: plain(studio.size) }))}
	<Slider slim value={studio.size} min={LEAST_SIZE} max={MOST_SIZE} step={0.5} disabled={!studio.grows} label={t('bosses.size')} valueText={t('bosses.times', { n: plain(studio.size) })} tone="#f7d25a" oninput={(x) => studio.grow(x)} onchange={rest} />

	{@render line(t('bosses.health'), t('bosses.hearts', { n: plain(boss.health / 2) }))}
	<Slider slim value={spot} min={0} max={HEALTH.length - 1} step={1} label={t('bosses.health')} valueText={t('bosses.hearts', { n: plain(boss.health / 2) })} tone="#ff5a4f" oninput={(x) => studio.slide({ health: HEALTH[x] }, 'health')} onchange={rest} />

	{@render line(t('bosses.lives'), String(boss.lives))}
	<Slider slim value={boss.lives} min={1} max={MOST_LIVES} step={1} label={t('bosses.lives')} valueText={String(boss.lives)} tone="#4be05c" oninput={(x) => studio.slide({ lives: x }, 'lives')} onchange={rest} />

	{@render line(t('bosses.hit'), t('bosses.hearts', { n: plain(boss.hit / 2) }))}
	<Slider slim value={boss.hit} min={1} max={MOST_HIT} step={1} label={t('bosses.hit')} valueText={t('bosses.hearts', { n: plain(boss.hit / 2) })} tone="#ff9f4a" oninput={(x) => studio.slide({ hit: x }, 'hit')} onchange={rest} />

	{@render line(t('bosses.speed'), `${boss.speed}%`)}
	<Slider slim value={boss.speed} min={LEAST_SPEED} max={MOST_SPEED} step={5} label={t('bosses.speed')} valueText={`${boss.speed}%`} tone="#5fc8ff" oninput={(x) => studio.slide({ speed: x }, 'speed')} onchange={rest} />
</section>

<style>
	.side {
		display: flex;
		flex-direction: column;
		gap: 7px;
		overflow: hidden auto;
		padding: 12px;
		border-radius: 18px;
		background: var(--ui-surface);
	}

	.mobs {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(44px, 1fr));
		gap: 6px;
	}

	.mob {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 46px;
		padding: 0;
		border: 0;
		border-radius: 11px;
		background: var(--ui-field);
		cursor: pointer;
	}

	.mob:hover {
		background: color-mix(in srgb, var(--ui-accent) 18%, var(--ui-field));
	}

	.mob--on,
	.mob--on:hover {
		background: color-mix(in srgb, var(--ui-accent) 34%, var(--ui-field));
		outline: 3px solid var(--ui-accent);
		outline-offset: -1px;
	}

	.line {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 8px;
		margin-top: 9px;
		color: var(--ui-text);
		font-size: 13px;
		font-weight: 650;
	}

	.line b {
		color: var(--ui-text-strong);
		font: 800 14px/1.2 var(--ui-head);
		white-space: nowrap;
	}
</style>
