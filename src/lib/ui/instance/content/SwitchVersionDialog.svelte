<script lang="ts">
	import PixelRunner from '#lib/ui/PixelRunner.svelte';
	import { changelogs } from '#lib/ui/catalog/changelogs.svelte.ts';
	import { onMount, untrack } from 'svelte';
	import { Check, Download, Eye, EyeOff, Search, TriangleAlert, X } from '@lucide/svelte';
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import Markdown from '#lib/ui/Markdown.svelte';
	import Modal from '#lib/ui/Modal.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { VersionSwitcher } from './VersionSwitcher.svelte.ts';

	let {
		rowId,
		path,
		title,
		onswitched,
		onclose
	}: { rowId: string; path: string; title: string; onswitched: () => void; onclose: () => void } = $props();

	const switcher = untrack(() => new VersionSwitcher(rowId, path));

	const date = new Intl.DateTimeFormat(intlTag(), { day: 'numeric', month: 'long', year: 'numeric' });

	async function apply() {
		if (await switcher.apply()) onswitched();
	}

	onMount(() => void switcher.load());

	$effect(() => {
		const p = switcher.picked;
		if (p && !p.changelogHtml.trim()) changelogs.want([p.id]);
	});

	function logOf(x: { id: string; changelogHtml: string }): string {
		return x.changelogHtml.trim() ? x.changelogHtml : (changelogs.of(x.id) ?? '');
	}
</script>

<Modal title={t('content.switch.title', { name: title })} {onclose} fit locked={switcher.switching}>
	<div class="dialog">
		<aside class="side">
			<label class="search">
				<Search size={15} />
				<input class="search__input" type="search" placeholder={t('content.switch.search')} bind:value={switcher.query} />
			</label>
			<div class="versions" role="listbox" aria-label={t('content.switch.title', { name: title })}>
				{#if switcher.loading}
					<p class="note"><PixelRunner size={14} /> {t('common.loading')}</p>
				{:else}
					{#each switcher.visible as v (v.id)}
						<button
							type="button"
							class="version"
							class:version--on={switcher.pickedId === v.id}
							role="option"
							aria-selected={switcher.pickedId === v.id}
							onclick={() => (switcher.pickedId = v.id)}
						>
							<span class="version__num">{v.number}</span>
							{#if v.channel && v.channel !== 'release'}<span class="tag">{v.channel}</span>{/if}
							{#if v.current}<span class="tag tag--cur">{t('content.switch.current')}</span>{/if}
						</button>
					{:else}
						<p class="note">{t('common.nothingFound')}</p>
					{/each}
				{/if}
			</div>
			<button type="button" class="toggle" onclick={() => (switcher.showIncompatible = !switcher.showIncompatible)}>
				{#if switcher.showIncompatible}<EyeOff size={15} />{:else}<Eye size={15} />{/if}
				{switcher.showIncompatible ? t('content.switch.hideIncompatible') : t('content.switch.showIncompatible')}
			</button>
		</aside>
		<section class="detail">
			{#if switcher.picked}
				{@const p = switcher.picked}
				<header class="detail__head">
					<h3 class="detail__title">{p.number}</h3>
					<span class="detail__date">{p.published ? date.format(new Date(p.published)) : ''}</span>
				</header>
				{#if !p.compatible}
					<p class="warn"><TriangleAlert size={15} /> {t('content.switch.incompatible', { game: switcher.list?.gameVersion ?? '' })}</p>
				{/if}
				<div class="detail__log">
					{#if logOf(p).trim()}<Markdown html={logOf(p)} />{:else if changelogs.loading(p.id)}<p class="note">{t('common.loading')}</p>{:else}<p class="note">{t('content.switch.noChangelog')}</p>{/if}
				</div>
			{/if}
		</section>
	</div>
	<p class="backup"><TriangleAlert size={15} /> {t('content.switch.backup')}</p>
	{#if switcher.error}<div class="ui-error" role="alert">{switcher.error}<ProxyFix text={switcher.error} onretry={switcher.list ? undefined : () => void switcher.load()} /></div>{/if}
	{#snippet actions()}
		<button type="button" class="ui-btn" disabled={switcher.switching} onclick={onclose}><X size={15} /> {t('common.cancel')}</button>
		<button type="button" class="ui-btn ui-btn--accent" disabled={!switcher.canSwitch} onclick={apply}>
			{#if switcher.switching}<PixelRunner size={15} />{:else}<Download size={15} />{/if}
			{t('content.switch.apply', { version: switcher.picked?.number ?? '' })}
		</button>
	{/snippet}
</Modal>

<style>
	.dialog {
		display: grid;
		grid-template-columns: 240px minmax(0, 1fr);
		gap: 16px;
		min-height: 320px;
		max-height: 56vh;
	}

	.side {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-height: 0;
	}

	.search {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 0 10px;
		border-radius: 10px;
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
	}

	.search__input {
		flex: 1;
		min-width: 0;
		padding: 8px 0;
		border: 0;
		outline: none;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
	}

	.versions {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 2px;
		min-height: 0;
		overflow-y: auto;
	}

	.version {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 8px 10px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text);
		font: inherit;
		font-size: 13px;
		text-align: left;
		cursor: pointer;
	}

	.version:hover {
		background: var(--ui-surface-hover);
	}

	.version--on,
	.version--on:hover {
		background: var(--ui-field);
		box-shadow: inset 0 0 0 2px var(--ui-text-muted);
		color: var(--ui-text-strong);
	}

	.version__num {
		flex: 1;
		overflow: hidden;
		font-weight: 600;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.tag {
		padding: 1px 7px;
		border-radius: 7px;
		background: var(--ui-field);
		color: var(--ui-text-muted);
		font-size: 11px;
	}

	.tag--cur {
		color: var(--ui-text-strong);
	}

	.toggle {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 6px 4px;
		border: 0;
		background: transparent;
		color: var(--ui-text-muted);
		font: inherit;
		font-size: 12px;
		cursor: pointer;
	}

	.toggle:hover {
		color: var(--ui-text-strong);
	}

	.detail {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 0;
		min-height: 0;
	}

	.detail__head {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
	}

	.detail__title {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 16px;
	}

	.detail__date {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.detail__log {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		padding: 10px 12px;
		border-radius: var(--ui-radius);
		background: var(--ui-field);
	}

	.warn,
	.backup {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: 0;
		color: var(--ui-warn, var(--ui-text-soft));
		font-size: 12px;
	}

	.backup {
		margin-top: 10px;
	}

	.note {
		margin: 10px 4px;
		color: var(--ui-text-muted);
		font-size: 13px;
	}
</style>
