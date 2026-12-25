<script lang="ts">
	import { Check, Copy, Image as ImageIcon, SquareTerminal, Scissors, TriangleAlert } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import { errorText } from '#lib/ui/home/describe.ts';
	import { bannersApi } from './api.ts';
	import BannerTile from './BannerTile.svelte';
	import { CHAT_MOST, giveCommand, pastedIn, type Place, type Target } from './command.ts';
	import { LOOM_LAYERS } from './design.ts';
	import { dyeCss } from './dyes.ts';
	import { loomPlan, loomTrouble, plain } from './loom.ts';
	import { paintFlat } from './pictures.ts';
	import type { BannerStudio } from './studio.svelte.ts';

	let { studio, shot, onclose }: { studio: BannerStudio; shot: (side: number) => string | null; onclose: () => void } = $props();

	type Way = 'command' | 'loom' | 'picture';

	const PLACE_KEY = 'banners-place';

	let place = $state<Place>(localStorage.getItem(PLACE_KEY) === 'server' ? 'server' : 'world');

	const kit = $derived(studio.kit!);
	const cloths = $derived(studio.cloths!);
	const { design, target, strangers } = $derived(studio);
	const command = $derived(pastedIn(place, giveCommand(kit.format, design, target)));
	const long = $derived(command.length > CHAT_MOST);
	const trouble = $derived(loomTrouble(kit, design));
	const plan = $derived(loomPlan(kit, design, target));
	const ways = $derived([
		{ id: 'command' as Way, label: t('banners.way.command'), icon: SquareTerminal },
		{ id: 'loom' as Way, label: t('banners.way.loom'), icon: Scissors },
		{ id: 'picture' as Way, label: t('banners.way.picture'), icon: ImageIcon }
	]);
	const targets = $derived([
		{ id: 'banner' as Target, label: t('banners.banner') },
		{ id: 'shield' as Target, label: t('banners.shield') }
	]);
	const giveBlock = $derived(pastedIn(place, `/give @p ${kit.format === 'numeric' ? 'minecraft:' : ''}command_block`));

	const places = $derived([
		{ id: 'world' as Place, label: t('banners.place.world') },
		{ id: 'server' as Place, label: t('banners.place.server') }
	]);

	function goTo(next: Place) {
		place = next;
		localStorage.setItem(PLACE_KEY, next);
	}

	let way = $state<Way>('command');
	let copied = $state<string | null>(null);
	let saving = $state(false);
	let kept = $state<string | null>(null);
	let error = $state<string | null>(null);
	const scene = $derived(way === 'picture' ? (void target, shot(640)) : null);

	async function copy(text: string) {
		error = null;
		try {
			await navigator.clipboard.writeText(text);
			copied = text;
		} catch (e) {
			error = errorText(e);
		}
	}

	function flat(): string {
		const canvas = document.createElement('canvas');
		const cloth = (target === 'shield' && cloths.shield) || cloths.banner;
		paintFlat(canvas, cloth, design, 24, target);
		return canvas.toDataURL('image/png');
	}

	async function keep(url: string | null) {
		if (!url || saving) return;
		saving = true;
		error = kept = null;
		try {
			kept = await bannersApi.picture(url.slice(url.indexOf(',') + 1), studio.title);
		} catch (e) {
			error = errorText(e);
		} finally {
			saving = false;
		}
	}
</script>

{#snippet line(text: string, label: string)}
	<div class="command">
		<code>{text}</code>
		<button type="button" class="ui-btn ui-btn--accent copy" onclick={() => void copy(text)}>
			{#if copied === text}<Check size={17} />{t('banners.copied')}{:else}<Copy size={16} />{label}{/if}
		</button>
	</div>
{/snippet}

<Modal title={t('banners.take')} wide {onclose}>
	<div class="bar">
		<Segments items={ways} value={way} label={t('banners.take')} onpick={(next) => (way = next)} />
		{#if kit.shield}<Segments items={targets} value={target} label={t('banners.what')} onpick={(next) => (studio.target = next)} />{/if}
	</div>

	{#if error}<div class="ui-error" role="alert">{error}</div>{/if}

	{#if way === 'command'}
		{#if strangers.length}
			<p class="warn"><TriangleAlert size={18} />{t('banners.strangers', { version: kit.version, names: strangers.map(plain).join(', ') })}</p>
		{:else}
			<div class="place">
				<span>{t('banners.place')}</span>
				<Segments items={places} value={place} label={t('banners.place')} onpick={goTo} />
			</div>
			{@render line(command, t('banners.copy'))}
			<ol class="how">
				<li>{t(place === 'server' ? 'banners.command.op' : 'banners.command.cheats')}</li>
				{#if long}
					<li>{t('banners.command.long', { n: command.length, most: CHAT_MOST })}{@render line(giveBlock, t('banners.copy'))}</li>
					<li>{t('banners.command.block')}{#if place === 'server'}{' '}{t('banners.command.blockOff')}{/if}</li>
				{:else}
					<li>{t('banners.command.chat')}</li>
					<li>{t('banners.command.enter')}</li>
				{/if}
			</ol>
			{#if place === 'server'}<p class="note">{t('banners.command.plugins')}</p>{/if}
			<p class="note">{t('banners.command.version', { version: kit.version })}</p>
		{/if}
	{:else if way === 'loom'}
		{#if trouble}
			<p class="warn"><TriangleAlert size={18} />{trouble === 'strangers' ? t('banners.strangers', { version: kit.version, names: strangers.map(plain).join(', ') }) : t(`banners.loom.${trouble}`, { version: kit.version, n: design.layers.length, most: LOOM_LAYERS })}</p>
		{:else}
			<h3>{t('banners.loom.need')}</h3>
			<ul class="needs">
				<li>{kit.loom}</li>
				<li><i style:background={dyeCss(design.base)}></i>{plan.banner}</li>
				{#each plan.dyes as d (d.color)}<li><i style:background={dyeCss(d.color)}></i>{d.name}{d.count > 1 ? ` × ${d.count}` : ''}</li>{/each}
				{#each plan.items as item (item)}<li>{item}</li>{/each}
				{#if plan.shield}<li>{kit.shieldName ?? t('banners.shield')}</li>{/if}
			</ul>
			{#if plan.items.length}<p class="note">{t('banners.loom.itemStays')}</p>{/if}
			<h3>{t('banners.loom.steps')}</h3>
			<ol class="steps">
				{#each plan.steps as s, i (i)}
					<li>
						<span class="steps__pic"><BannerTile {cloths} design={{ base: design.base, layers: design.layers.slice(0, i + 1) }} /></span>
						<span><b>{i + 1}. {s.name}</b>{t('banners.loom.dye', { dye: s.dye })}{#if s.needsItem}<br />{t('banners.loom.item', { item: s.item ?? plain(s.pattern) })}{/if}</span>
					</li>
				{:else}
					<li>{t('banners.loom.plain')}</li>
				{/each}
				{#if plan.shield}
					<li>
						<span class="steps__pic"><BannerTile {cloths} {design} target="shield" /></span>
						<span><b>{plan.steps.length + 1}. {kit.shieldName ?? t('banners.shield')}</b>{t('banners.loom.shield')}</span>
					</li>
				{/if}
			</ol>
		{/if}
	{:else}
		<div class="pictures">
			<figure>
				<div class="frame frame--flat"><span><BannerTile {cloths} {design} {target} /></span></div>
				<button type="button" class="ui-btn" disabled={saving} onclick={() => void keep(flat())}><ImageIcon size={16} />{t('banners.picture.flat')}</button>
			</figure>
			<figure>
				<div class="frame">{#if scene}<img src={scene} alt="" />{/if}</div>
				<button type="button" class="ui-btn ui-btn--accent" disabled={saving} onclick={() => void keep(shot(1200))}><ImageIcon size={16} />{t('banners.picture.scene')}</button>
			</figure>
		</div>
		<p class="note" aria-live="polite">{kept ? t('banners.picture.kept', { path: kept }) : t('banners.picture.where')}</p>
	{/if}
</Modal>

<style>
	.bar {
		display: flex;
		flex-wrap: wrap;
		justify-content: space-between;
		gap: 10px;
		margin-bottom: 16px;
	}

	.command {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px;
		border-radius: 13px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
	}

	code {
		flex: 1;
		max-height: 108px;
		min-width: 0;
		overflow: auto;
		color: var(--ui-text);
		font: 13px/1.5 ui-monospace, Consolas, monospace;
		overflow-wrap: anywhere;
		user-select: text;
	}

	.copy {
		height: 40px;
		flex-shrink: 0;
		padding: 0 16px;
		font-weight: 800;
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

	.how .command {
		margin-top: 9px;
	}

	.note {
		margin: 14px 0 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
		overflow-wrap: anywhere;
	}

	.warn {
		display: flex;
		gap: 11px;
		margin: 0;
		padding: 14px 16px;
		border-radius: 13px;
		background: #f7d25a;
		color: #1a0b13;
		font-size: 14px;
		font-weight: 600;
		line-height: 1.5;
	}

	.warn :global(svg) {
		flex-shrink: 0;
		margin-top: 1px;
	}

	h3 {
		margin: 18px 0 9px;
		color: var(--ui-text-strong);
		font: 800 16px/1.3 var(--ui-head);
	}

	.bar + h3 {
		margin-top: 0;
	}

	.needs {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.needs li {
		display: flex;
		align-items: center;
		gap: 7px;
		padding: 6px 11px;
		border-radius: 9px;
		background: var(--ui-chip);
		color: var(--ui-text);
		font-size: 13px;
		font-weight: 600;
	}

	.needs i {
		width: 13px;
		height: 13px;
		border-radius: 4px;
		box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.25);
	}

	.steps {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
		gap: 10px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.steps li {
		display: flex;
		align-items: center;
		gap: 13px;
		padding: 10px;
		border-radius: 13px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.45;
	}

	.steps b {
		display: block;
		color: var(--ui-text-strong);
	}

	.steps__pic {
		width: 38px;
		flex-shrink: 0;
		overflow: hidden;
		border-radius: 5px;
	}

	.pictures {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 14px;
	}

	figure {
		display: flex;
		flex-direction: column;
		gap: 11px;
		margin: 0;
	}

	.frame {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 270px;
		border-radius: 14px;
		background: #3a4152;
	}

	.frame--flat span {
		width: 118px;
	}

	.frame img {
		height: 100%;
	}

	figure .ui-btn {
		height: 38px;
	}
</style>
