<script lang="ts">
	import { onMount } from 'svelte';
	import { Check, FileDown, Package, Trash2 } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { displayName, errorText, splitVersionId } from '#lib/ui/home/describe.ts';
	import { library } from '#lib/ui/library.svelte.ts';
	import Modal from '#lib/ui/Modal.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import Select from '#lib/ui/Select.svelte';
	import { tip } from '#lib/ui/tooltip.ts';
	import CopyLine from '../CopyLine.svelte';
	import { decorApi } from './api.ts';
	import { flatTotem, skinSheet } from './canvas.ts';
	import { giveCommand } from './design.ts';
	import { sheetsOf } from './pack.ts';
	import type { DecorStudio } from './studio.svelte.ts';

	let { studio, onclose }: { studio: DecorStudio; onclose: () => void } = $props();

	type Way = 'build' | 'file';

	let way = $state<Way>('build');
	let inside = $state.raw<ReadonlySet<string>>(new Set());
	let busy = $state<string | null>(null);
	type Gift = { name: string; art: string | null; command: string };
	let done = $state.raw<{ name: string; how: 'put' | 'gone'; gifts: Gift[]; random: boolean } | null>(null);
	let error = $state<string | null>(null);
	let file = $state<string | null>(null);

	const kit = $derived(studio.kit!);
	const gameOf = (row: { sourceVersionId: string }) => splitVersionId(row.sourceVersionId).game;
	const rows = $derived(library.rows.filter((row) => gameOf(row) === kit.version).sort((a, b) => (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0)));
	const ways = $derived([
		{ id: 'build' as Way, label: t('decor.way.build') },
		{ id: 'file' as Way, label: t('decor.way.file') }
	]);

	async function turn(version: string) {
		done = null;
		error = null;
		file = null;
		await studio.use(version);
		error = studio.error;
		await look();
	}

	async function look() {
		const found = await Promise.all(rows.map(async ({ rowId }) => ((await decorApi.inside(rowId).catch(() => false)) ? [rowId] : [])));
		inside = new Set(found.flat());
	}

	onMount(() => void look());

	async function work(key: string, act: () => Promise<void>) {
		if (busy) return;
		busy = key;
		error = null;
		done = null;
		try {
			await act();
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = null;
		}
	}

	const put = (row: (typeof rows)[number]) =>
		work(row.rowId, async () => {
			await decorApi.put(row.rowId, await sheetsOf(kit, studio.work, studio.suit));
			await look();
			const mine = studio.changed;
			const gifts: Gift[] = mine.flatMap((p) => {
				const command = giveCommand(kit.version, p.id);
				return command ? [{ name: p.name, art: studio.artOf(p), command }] : [];
			});
			if (studio.work.totem.look !== 'game') gifts.unshift({ name: t('decor.totem'), art: flatTotem(await skinSheet(studio.suit.url), studio.suit.variant === 'slim').toDataURL(), command: '/give @s totem_of_undying' });
			done = { name: displayName(row), how: 'put', gifts, random: mine.length > 0 && !giveCommand(kit.version, mine[0].id) };
		});

	const takeOut = (row: (typeof rows)[number]) =>
		work(row.rowId, async () => {
			await decorApi.put(row.rowId, {});
			await look();
			done = { name: displayName(row), how: 'gone', gifts: [], random: false };
		});

	const toFile = () =>
		work('file', async () => {
			file = await decorApi.file(kit.version, t('decor.fileName'), await sheetsOf(kit, studio.work, studio.suit));
		});
</script>

<Modal title={t('banners.take')} wide {onclose}>
	<div class="ways"><Segments items={ways} value={way} label={t('recipes.way')} onpick={(next) => (way = next)} /></div>
	<div class="version">
		<b>{t('banners.version')}</b>
		<span><Select value={studio.version} options={studio.versions.map((v) => ({ value: v, label: `Minecraft ${v}` }))} label={t('banners.version')} onchange={(v) => void turn(v)} /></span>
	</div>

	{#if error}<div class="ui-error" role="alert">{error}</div>{/if}

	{#if way === 'file'}
		<ol>
			<li>{t('decor.file.save')}</li>
			<li>{t('decor.file.put')}</li>
			<li>{t('decor.file.on')}</li>
		</ol>
		<div class="foot">
			<button type="button" class="ui-btn ui-btn--accent big" disabled={!!busy} onclick={() => void toFile()}><FileDown size={17} />{t('recipes.file.button')}</button>
			{#if file}<span class="path">{file}</span>{/if}
		</div>
		<p class="note">{t('decor.onlyVersion', { version: kit.version })}</p>
	{:else}
		{#if done}
			<p class="good" role="status"><Check size={18} strokeWidth={3} />{t(done.how === 'put' ? 'decor.done.put' : 'decor.done.gone', { name: done.name })}</p>
			{#if done.gifts.length}
				<p class="lead">{t('decor.get')}</p>
				<div class="gifts">
					{#each done.gifts as { name, art, command } (command)}
						<div class="gift">
							<span class="gift__art">{#if art}<img src={art} alt={name} draggable="false" />{/if}</span>
							<div class="gift__line"><CopyLine text={command} /></div>
						</div>
					{/each}
				</div>
			{/if}
			{#if done.random}<p class="lead">{t('decor.fact.random')}</p>{/if}
		{/if}
		{#if rows.length}
			<p class="lead">{t('decor.pickBuild')}</p>
			<ul>
				{#each rows as row (row.rowId)}
					{@const has = inside.has(row.rowId)}
					<li>
						<span class="mark"><Package size={20} /></span>
						<span class="text"><b>{displayName(row)}</b><span>Minecraft {gameOf(row)}{#if has}{' · '}{t('decor.isInside')}{/if}</span></span>
						{#if has}
							<button type="button" class="ui-icon-btn" disabled={!!busy} aria-label={t('decor.takeOut')} use:tip={{ text: t('decor.takeOut'), side: 'top' }} onclick={() => void takeOut(row)}><Trash2 size={17} /></button>
						{/if}
						<button type="button" class="ui-btn ui-btn--accent big" disabled={!!busy || studio.empty} onclick={() => void put(row)}>{t(has ? 'decor.putAgain' : 'decor.put')}</button>
					</li>
				{/each}
			</ul>
			<ul class="facts">
				<li>{t('decor.fact.look')}</li>
				<li>{t('decor.fact.friends')}</li>
			</ul>
		{:else}
			<p class="lead">{t('decor.noBuilds')}</p>
		{/if}
	{/if}
</Modal>

<style>
	.ways {
		margin-bottom: 16px;
	}

	.version {
		display: flex;
		align-items: center;
		gap: 13px;
		margin-bottom: 18px;
		color: var(--ui-text-strong);
		font-size: 14px;
	}

	.version span {
		width: 200px;
	}

	.lead,
	.note,
	.path {
		margin: 0 0 12px;
		color: var(--ui-text-soft);
		font-size: 14px;
		line-height: 1.5;
	}

	.note {
		margin: 14px 0 0;
		font-size: 13px;
	}

	.path {
		margin: 0;
		font-size: 13px;
		overflow-wrap: anywhere;
	}

	ul {
		display: grid;
		gap: 7px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 9px 11px;
		border-radius: 13px;
		background: var(--ui-field);
	}

	ol,
	.facts {
		display: grid;
		gap: 9px;
		margin: 16px 0 0;
		padding-left: 22px;
		color: var(--ui-text);
		font-size: 14px;
		line-height: 1.5;
		list-style: disc;
	}

	ol {
		margin-top: 0;
		list-style: decimal;
	}

	ol li,
	.facts li {
		display: list-item;
		padding: 0;
		background: none;
	}

	.gifts {
		display: grid;
		gap: 7px;
		max-height: 250px;
		margin-bottom: 20px;
		overflow: hidden auto;
	}

	.gift {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.gift__art {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 68px;
		height: 68px;
		flex-shrink: 0;
	}

	.gift__art img {
		width: 100%;
		height: 100%;
		object-fit: contain;
		image-rendering: pixelated;
	}

	.gift__line {
		flex: 1;
		min-width: 0;
	}

	.mark {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		flex-shrink: 0;
		border-radius: 9px;
		background: var(--ui-chip);
		color: var(--ui-text-soft);
	}

	.text {
		display: grid;
		flex: 1;
		gap: 2px;
		min-width: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
		overflow-wrap: anywhere;
	}

	.text b {
		color: var(--ui-text-strong);
		font-size: 15px;
	}

	.big {
		height: 40px;
		flex-shrink: 0;
		padding: 0 18px;
	}

	.foot {
		display: flex;
		align-items: center;
		gap: 14px;
		margin-top: 17px;
	}

	.good {
		display: flex;
		align-items: center;
		gap: 11px;
		margin: 0 0 13px;
		padding: 12px 15px;
		border-radius: 13px;
		background: #73b454;
		color: #1a0b13;
		font-size: 14px;
		font-weight: 600;
		line-height: 1.5;
	}

	.good :global(svg) {
		flex-shrink: 0;
	}
</style>
