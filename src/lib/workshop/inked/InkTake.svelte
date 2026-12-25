<script lang="ts">
	import { TriangleAlert } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import CopyLine from '../CopyLine.svelte';
	import { dyed, type Chunk } from './ink.ts';
	import InkLine from './InkLine.svelte';
	import { VIEWS, type InkStudio } from './studio.svelte.ts';
	import { CHAT_MOST, fitted, inkedChat, inkedItem, inkedMotd, inkedPlugin, inkedSign, onServer, type Host, type View } from './write.ts';

	let { studio, onclose }: { studio: InkStudio; onclose: () => void } = $props();

	type Where = 'world' | 'server';
	type Way = 'short' | 'full';

	const PLACE_KEY = 'banners-place';

	let where = $state<Where>(localStorage.getItem(PLACE_KEY) === 'server' ? 'server' : 'world');
	let way = $state<Way>('short');

	const kit = $derived(studio.kit!);
	const { design, place, units, sixteen, spoken, hosted } = $derived(studio);
	const styles = $derived(design.styles);
	const flat = $derived({ ...design, text: units.join('') });
	const inks = $derived((step: number) => dyed(units, design.stops, { step, sixteen }));

	function command(step: number): string {
		const line = place === 'sign' ? inkedSign(kit, studio.dyedLines(step), styles) : place === 'item' ? inkedItem(kit, inks(step), styles, studio.item!.id) : inkedChat(kit, inks(step), styles);
		return where === 'server' ? onServer(line) : line;
	}

	const inWorld = $derived(place === 'chat' || place === 'sign' || place === 'item');
	const write = $derived(inWorld ? command : (step: number) => inkedPlugin(flat, spoken, step));
	const fit = $derived(place === 'motd' || studio.unnamed ? null : fitted(write, units.length));
	const full = $derived(place === 'motd' ? inkedMotd(studio.dyedRows(1), styles, hosted) : studio.unnamed ? '' : write(1));
	const stepped = $derived(!!fit && fit.step > 1);
	const short = $derived(stepped && (way === 'short' || !inWorld));
	const line = $derived(short ? fit!.line : full);
	const long = $derived(place !== 'motd' && line.length > CHAT_MOST);
	const shown = $derived.by((): Chunk[][] => {
		const step = short ? fit!.step : 1;
		return studio.tall > 1 ? studio.dyedLines(step).slice(0, studio.tall) : [inks(step)];
	});
	const block = $derived.by(() => {
		const give = `/give @p ${kit.format === 'numeric' ? 'minecraft:' : ''}command_block`;
		return where === 'server' ? onServer(give) : give;
	});

	const wheres = $derived([
		{ id: 'world' as Where, label: t('banners.place.world') },
		{ id: 'server' as Where, label: t('banners.place.server') }
	]);
	const ways = $derived([
		{ id: 'short' as Way, label: t('ink.way.short') },
		{ id: 'full' as Way, label: t('ink.way.full') }
	]);
	const views = $derived(studio.views.map(({ id }, i) => ({ id, label: t('ink.view', { n: i + 1 }) })));
	const hosts = $derived([
		{ id: 'plain' as Host, label: t('ink.host.plain') },
		{ id: 'paper' as Host, label: t('ink.host.paper') }
	]);

	function goTo(next: Where) {
		where = next;
		localStorage.setItem(PLACE_KEY, next);
	}

	function toWorld() {
		goTo('world');
		studio.go('chat');
	}

	function see(next: View) {
		studio.view = next;
		studio.keepDesk();
	}

	function live(next: Host) {
		studio.host = next;
		studio.keepDesk();
	}
</script>

<Modal title={t('banners.take')} wide {onclose}>
	{#if studio.face}
		<div class="look">{#each shown as chunks, i (i)}<InkLine face={studio.face} learned={studio.learned} {chunks} {styles} scale={3} />{/each}</div>
	{/if}

	{#if studio.unnamed}
		<p class="warn"><TriangleAlert size={18} />{t('ink.say.itemOld', { version: kit.version })}</p>
	{:else if inWorld}
		<div class="ask">
			<span>{t('banners.place')}</span>
			<Segments items={wheres} value={where} label={t('banners.place')} onpick={goTo} />
		</div>
		{#if stepped}
			<div class="ask">
				<span>{t('ink.way')}</span>
				<Segments items={ways} value={way} label={t('ink.way')} onpick={(next) => (way = next)} />
			</div>
		{/if}
		<CopyLine text={line} />
		<ol>
			<li>{t(where === 'server' ? 'banners.command.op' : 'banners.command.cheats')}</li>
			{#if long}
				<li>{t('banners.command.long', { n: line.length, most: CHAT_MOST })}<div class="more"><CopyLine text={block} /></div></li>
				<li>{t('banners.command.block')}{#if where === 'server'}{' '}{t('banners.command.blockOff')}{/if}</li>
			{:else}
				<li>{t('banners.command.chat')}</li>
				<li>{t(`ink.done.${place as 'chat' | 'sign' | 'item'}`)}</li>
			{/if}
		</ol>
		{#if short}<p class="note">{t('ink.stepped')}</p>{/if}
		{#if studio.spills}<p class="note">{t('ink.say.signLong')}</p>{/if}
		<p class="note">{t('banners.command.version', { version: kit.version })}</p>
	{:else if place === 'server'}
		<div class="warn warn--ask"><TriangleAlert size={18} /><span>{t('ink.server.plain')}</span><button type="button" class="ui-btn" onclick={toWorld}>{t('ink.server.toWorld')}</button></div>
		{#if views.length > 1}
			<div class="ask">
				<span>{t('ink.viewAsk')}</span>
				<Segments items={views} value={spoken} label={t('ink.viewAsk')} onpick={see} />
			</div>
		{/if}
		{#if long}
			<p class="warn"><TriangleAlert size={18} />{t('ink.tooLong', { n: line.length, most: CHAT_MOST })}</p>
		{/if}
		<CopyLine text={line} />
		<p class="tech">{t('ink.forAdmin', { name: VIEWS.find((v) => v.id === spoken)!.name })}</p>
		<ol>
			<li>{t('ink.server.paste')}</li>
			<li>{t('ink.server.closed')}</li>
		</ol>
		{#if short}<p class="note">{t('ink.stepped')}</p>{/if}
	{:else}
		{#if studio.hex}
			<div class="ask">
				<span>{t('ink.host')}</span>
				<Segments items={hosts} value={hosted} label={t('ink.host')} onpick={live} />
			</div>
		{/if}
		<CopyLine text={line} />
		<p class="tech">{t('ink.forAdmin', { name: hosted === 'paper' ? 'server.properties, §x§R§R§G§G§B§B' : 'server.properties, §0–§f' })}</p>
		<ol>
			<li>{t('ink.motd.open')}</li>
			<li>{t('ink.motd.replace')}</li>
			<li>{t('ink.motd.restart')}</li>
		</ol>
		<p class="note">{t(hosted === 'paper' ? 'ink.motd.paper' : 'ink.say.sixteenHere')}</p>
	{/if}
</Modal>

<style>
	.look {
		display: flex;
		flex-direction: column;
		gap: 4px;
		align-items: center;
		justify-content: center;
		min-height: 78px;
		box-sizing: border-box;
		margin-bottom: 16px;
		padding: 14px 18px;
		border-radius: 14px;
		background: #17131b;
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

	.warn--ask {
		align-items: center;
	}

	.warn--ask span {
		flex: 1;
	}

	.warn--ask button {
		flex-shrink: 0;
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

	.note,
	.tech {
		margin: 14px 0 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		line-height: 1.5;
	}

	.tech {
		margin: 8px 2px 0;
		font-size: 12px;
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
