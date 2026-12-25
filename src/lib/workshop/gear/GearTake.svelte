<script lang="ts">
	import { TriangleAlert } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import CopyLine from '../CopyLine.svelte';
	import { CHAT_MOST, fitted, onServer } from '../inked/write.ts';
	import ThingIcon from '../recipes/ThingIcon.svelte';
	import type { Piece } from './design.ts';
	import GearHonest from './GearHonest.svelte';
	import { iconOf, type GearStudio } from './studio.svelte.ts';
	import { chestCommand, gearCommand, unitsOf } from './write.ts';

	let { studio, onclose }: { studio: GearStudio; onclose: () => void } = $props();

	type How = 'command' | 'honest';
	type What = 'piece' | 'chest' | 'each';
	type Where = 'world' | 'server';
	type Way = 'short' | 'full';

	const PLACE_KEY = 'banners-place';
	const BLOCK_MOST = 32500;

	let how = $state<How>('command');
	let asked = $state<What | null>(null);
	let where = $state<Where>(localStorage.getItem(PLACE_KEY) === 'server' ? 'server' : 'world');
	let way = $state<Way>('short');

	const kit = $derived(studio.kit!);
	const pieces = $derived(studio.pieces);
	const chest = $derived(pieces.length > 1 && chestCommand(kit, pieces) !== null);
	const what = $derived<What>((asked === 'piece' && !studio.piece) || (asked === 'chest' && !chest) ? 'each' : (asked ?? 'each'));
	const hosted = $derived((line: string) => (where === 'server' ? onServer(line) : line));

	type Taken = { piece: Piece | null; line: string; stepped: boolean };
	function taken(piece: Piece | null, list: readonly Piece[], write: (step: number) => string): Taken {
		const letters = Math.max(0, ...list.flatMap((p) => [p.name, p.lore].map((text) => (text && text.stops.length > 1 ? unitsOf(text).length : 0))));
		const full = hosted(write(1));
		const fit = letters > 1 && full.length > CHAT_MOST ? fitted((step) => hosted(write(step)), letters) : null;
		return { piece, line: fit && way === 'short' ? fit.line : full, stepped: !!fit };
	}

	const lines = $derived.by((): Taken[] => {
		if (what === 'chest') return [taken(null, pieces, (step) => chestCommand(kit, pieces, step)!)];
		const list = what === 'piece' && studio.piece ? [studio.piece] : pieces;
		return list.map((piece) => taken(piece, [piece], (step) => gearCommand(kit, piece, step)));
	});
	const longest = $derived(Math.max(0, ...lines.map((l) => l.line.length)));
	const long = $derived(longest > CHAT_MOST);
	const brief = $derived(lines.some((l) => l.line.length <= CHAT_MOST));
	const huge = $derived(longest > BLOCK_MOST);
	const block = $derived(hosted(`/give @p ${kit.format === 'numeric' ? 'minecraft:' : ''}command_block`));

	const hows = $derived([
		{ id: 'command' as How, label: t('gear.how.command') },
		{ id: 'honest' as How, label: t('gear.how.honest') }
	]);
	const whats = $derived([
		{ id: 'each' as What, label: t('gear.what.each') },
		...(studio.piece ? [{ id: 'piece' as What, label: t('gear.what.piece') }] : []),
		...(chest ? [{ id: 'chest' as What, label: t('gear.what.chest') }] : [])
	]);
	const wheres = $derived([
		{ id: 'world' as Where, label: t('banners.place.world') },
		{ id: 'server' as Where, label: t('banners.place.server') }
	]);
	const ways = $derived([
		{ id: 'short' as Way, label: t('ink.way.short') },
		{ id: 'full' as Way, label: t('ink.way.full') }
	]);

	function goTo(next: Where) {
		where = next;
		localStorage.setItem(PLACE_KEY, next);
	}
</script>

<Modal title={t('banners.take')} wide {onclose}>
	<div class="hows"><Segments items={hows} value={how} label={t('gear.how')} onpick={(next) => (how = next)} /></div>
	{#if how === 'honest'}
		<GearHonest {studio} />
	{:else}
		{#if pieces.length > 1}
			<div class="ask">
				<span>{t('gear.what')}</span>
				<Segments items={whats} value={what} label={t('gear.what')} onpick={(next) => (asked = next)} />
			</div>
		{/if}
		<div class="ask">
			<span>{t('banners.place')}</span>
			<Segments items={wheres} value={where} label={t('banners.place')} onpick={goTo} />
		</div>
		{#if lines.some((l) => l.stepped)}
			<div class="ask">
				<span>{t('ink.way')}</span>
				<Segments items={ways} value={way} label={t('ink.way')} onpick={(next) => (way = next)} />
			</div>
		{/if}
		{#if huge}
			<p class="warn"><TriangleAlert size={18} />{t('gear.huge')}</p>
		{/if}
		<div class="lines">
			{#each lines as { piece, line }, i (i)}
				<div class="line">
					{#if piece && lines.length > 1}<span class="line__icon" use:tip={{ text: studio.name(piece.id), side: 'top' }}><ThingIcon {studio} id={iconOf(piece)} /></span>{/if}
					<div class="line__text"><CopyLine text={line} /></div>
				</div>
			{/each}
		</div>
		<ol>
			<li>{t(where === 'server' ? 'banners.command.op' : 'banners.command.cheats')}</li>
			{#if brief}
				<li>{t('banners.command.chat')}</li>
				<li>{t('banners.command.enter')}</li>
			{/if}
			{#if long}
				<li>{t('banners.command.long', { n: longest, most: CHAT_MOST })}<div class="more"><CopyLine text={block} /></div></li>
				<li>{t('banners.command.block')}{#if where === 'server'}{' '}{t('banners.command.blockOff')}{/if}</li>
			{/if}
			{#if what === 'chest'}<li>{t('gear.chestOpen')}</li>{/if}
		</ol>
		{#if way === 'short' && lines.some((l) => l.stepped)}<p class="note">{t('ink.stepped')}</p>{/if}
		<p class="note">{t('banners.command.version', { version: kit.version })}</p>
	{/if}
</Modal>

<style>
	.hows {
		margin-bottom: 16px;
	}

	.ask {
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

	.lines {
		display: grid;
		gap: 9px;
	}

	.line {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.line__icon {
		width: 32px;
		flex-shrink: 0;
	}

	.line__text {
		flex: 1;
		min-width: 0;
	}

	ol {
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

	.warn {
		display: flex;
		gap: 11px;
		margin: 0 0 12px;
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
</style>
