<script lang="ts">
	import { ChevronDown, X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import Pixel from '../about/Pixel.svelte';
	import NickText from '../NickText.svelte';
	import { downloads, type Note } from './downloads.svelte.ts';
	import FinishedRow from './FinishedRow.svelte';
	import JobRow from './JobRow.svelte';
	import KindGlyph from './KindGlyph.svelte';
	import WaitLine from './WaitLine.svelte';
	import type { Job } from './types.ts';
	import { speedText } from './words.ts';

	const has = $derived(downloads.finished.length + downloads.notes.length > 0);
	const empty = $derived(!has && !downloads.active);
	const failed = $derived(downloads.failed.length > 0 || downloads.notes.some((n) => n.bad));
	const phrase = $derived.by(() => {
		if (downloads.fighting) return t('crate.pixel.fight');
		if (downloads.busy === 'paused') return t('crate.pixel.paused');
		if (downloads.running.length) return t('crate.pixel.carry');
		if (downloads.queued.length) return t('crate.pixel.line');
		if (failed) return t('crate.pixel.failed');
		return t(downloads.brought.length + downloads.notes.length ? 'crate.pixel.done' : 'crate.pixel.idle');
	});
	const speed = $derived(speedText(downloads.speed));
	const hint = $derived(downloads.running.map((j) => downloads.hintOf(j)).find(Boolean) ?? null);
</script>

{#snippet shelf(name: string, notes: Note[], jobs: Job[], clearable: boolean)}
	<div class="cap cap--row">
		<h3>{name}</h3>
		{#if clearable}<button type="button" class="clear" onclick={() => downloads.clear()}>{t('crate.clear')}</button>{/if}
	</div>
	<ul class="list list--tight">
		{#each notes as note (note.id)}
			<li class="note">
				<KindGlyph kind="note" bad={note.bad} />
				<span class="note__text" class:note__text--bad={note.bad}><NickText text={note.text} /></span>
				<button type="button" class="ui-icon-btn" aria-label={t('common.close')} onclick={() => downloads.forgetNote(note.id)}><X size={14} /></button>
			</li>
		{/each}
		{#each jobs as job (job.id)}<FinishedRow {job} />{/each}
	</ul>
{/snippet}

<header class="top" class:top--alone={empty}>
	<Pixel size={58} />
	<div class="top__say">
		<span class="top__phrase">{phrase}</span>
		{#if speed}<span class="top__speed">{speed}</span>{/if}
	</div>
	<button type="button" class="ui-btn top__hide" onclick={() => downloads.show(false)}><ChevronDown size={15} />{t('import.hide')}</button>
</header>

{#if !empty}
	<div class="body">
		{#if downloads.running.length}
			<ul class="list">
				{#each downloads.running as job (job.id)}<JobRow {job} />{/each}
			</ul>
			{#if downloads.fighting || downloads.busy === 'paused'}<p class="safe">{t('crate.safe')}</p>{:else}<WaitLine {hint} />{/if}
		{/if}
		{#if downloads.queued.length}
			<h3 class="cap">{t('crate.queue')}</h3>
			<ul class="list">
				{#each downloads.queued as job (job.id)}<JobRow {job} />{/each}
			</ul>
		{/if}
		{#if has}
			{@const bad = downloads.notes.filter((n) => n.bad)}
			{@const good = downloads.notes.filter((n) => !n.bad)}
			{@const troubled = downloads.failed.length + bad.length > 0}
			{#if troubled}{@render shelf(t('crate.mood.failed'), bad, downloads.failed, true)}{/if}
			{#if downloads.brought.length + good.length > 0}{@render shelf(t('crate.brought'), good, downloads.brought, !troubled)}{/if}
			{#if downloads.earlier.length}{@render shelf(t('crate.earlier'), [], downloads.earlier, !troubled && downloads.brought.length + good.length === 0)}{/if}
		{/if}
	</div>
{/if}

<style>
	.top {
		display: flex;
		align-items: center;
		gap: 12px;
		flex-shrink: 0;
		padding: 12px 12px 10px 14px;
		border-bottom: 2px solid var(--ui-ink);
		background: var(--ui-pixel-card);
	}

	.top--alone {
		padding-bottom: 12px;
		border-bottom: none;
	}

	.top__say {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.top__phrase {
		color: var(--ui-text-strong);
		font-family: var(--ui-head);
		font-size: 17px;
		font-weight: 800;
		line-height: 1.2;
	}

	.top__hide {
		flex-shrink: 0;
		gap: 5px;
		height: 30px;
		padding: 0 12px 0 9px;
		font-size: 13px;
	}

	.top__speed {
		color: var(--ui-text-soft);
		font-size: 12px;
		font-variant-numeric: tabular-nums;
	}

	.body {
		display: flex;
		flex-direction: column;
		gap: 10px;
		min-height: 0;
		overflow-y: auto;
		padding: 12px;
	}

	.list {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.list--tight {
		gap: 0;
	}

	.cap,
	.cap h3 {
		margin: 0;
		color: var(--ui-text-soft);
		font-size: 13px;
	}

	.cap {
		margin-top: 4px;
	}

	.cap--row {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.clear {
		padding: 3px 6px;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: var(--ui-text-muted);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.clear:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.note {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 7px 4px;
	}

	.note__text {
		flex: 1;
		min-width: 0;
		overflow-wrap: anywhere;
		color: var(--ui-text-soft);
		font-size: 12.5px;
		line-height: 1.4;
	}

	.note__text--bad {
		color: var(--ui-danger);
	}

	.safe {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.45;
	}
</style>
