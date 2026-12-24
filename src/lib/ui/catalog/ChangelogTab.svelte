<script lang="ts">
	import { intlTag, t } from '#lib/i18n/index.svelte.ts';
	import Pagination from './Pagination.svelte';
	import FileDownloadButton from './FileDownloadButton.svelte';
	import { relativeTime } from './types';
	import { changelogs } from './changelogs.svelte.ts';

	type Entry = { id: string; name: string; versionNumber: string; versionType: string; published: string; changelogHtml: string; fileName?: string | null };

	let {
		versions,
		color = null,
		onlink
	}: {
		versions: readonly Entry[];
		color?: string | null;
		onlink: (e: MouseEvent) => void;
	} = $props();

	const PER_PAGE = 20;
	const dateFormat = new Intl.DateTimeFormat(intlTag(), { day: 'numeric', month: 'long', year: 'numeric' });

	let page = $state(1);
	let top = $state<HTMLElement | null>(null);

	const pages = $derived(Math.max(1, Math.ceil(versions.length / PER_PAGE)));
	const shown = $derived(versions.slice((Math.min(page, pages) - 1) * PER_PAGE, Math.min(page, pages) * PER_PAGE));

	$effect(() => {
		changelogs.want(shown.filter((v) => !v.changelogHtml.trim()).map((v) => v.id));
	});

	function channelName(c: string): string {
		return t(`project.type.${c === 'beta' || c === 'alpha' ? c : 'release'}`);
	}

	function goto(next: number) {
		page = next;
		top?.scrollIntoView({ block: 'start', behavior: 'smooth' });
	}

	function formatDate(iso: string): string {
		const at = Date.parse(iso);
		return Number.isNaN(at) ? '' : dateFormat.format(at);
	}

	function logOf(x: { id: string; changelogHtml: string }): string {
		return x.changelogHtml.trim() ? x.changelogHtml : (changelogs.of(x.id) ?? '');
	}
</script>

<div class="wrap" bind:this={top}>
	<Pagination top page={Math.min(page, pages)} {pages} onpage={goto} />
	<ol class="log ui-glass" style:--bar={color}>
		{#each shown as v (v.id)}
			<li class="entry entry--{v.versionType}">
				<span class="entry__bar" aria-hidden="true"></span>
				<div class="entry__main">
					<header class="entry__head">
						<h3 class="entry__title">{v.versionNumber || v.name}</h3>
						<span class="entry__type entry__type--{v.versionType}">{channelName(v.versionType)}</span>
						<span class="entry__date" title={formatDate(v.published)}>{relativeTime(v.published)}</span>
						<span class="entry__file"><FileDownloadButton versionId={v.id} fileName={v.fileName ?? null} /></span>
					</header>
					{#if logOf(v).trim()}
						<div class="md" role="presentation" onclick={onlink}>{@html logOf(v)}</div>
					{:else if changelogs.loading(v.id)}
						<p class="none">{t('common.loading')}</p>
					{:else}
						<p class="none">{t('project.noChangelog')}</p>
					{/if}
				</div>
			</li>
		{/each}
	</ol>
	<Pagination page={Math.min(page, pages)} {pages} onpage={goto} />
</div>

<style>
	.wrap {
		display: flex;
		flex-direction: column;
		gap: 10px;
		scroll-margin-top: 12px;
	}

	.log {
		display: flex;
		flex-direction: column;
		margin: 0;
		padding: 16px 18px;
		border-radius: var(--ui-radius-lg);
		list-style: none;
	}

	.entry {
		display: flex;
		gap: 14px;
		padding-bottom: 18px;
	}

	.entry:last-child {
		padding-bottom: 0;
	}

	.entry__bar {
		position: relative;
		flex-shrink: 0;
		width: 4px;
		margin: 4px 5px 0;
		border-radius: 999px;
		background: var(--bar, var(--ui-accent));
	}

	.entry__bar::before {
		content: '';
		position: absolute;
		top: 0;
		left: 50%;
		width: 14px;
		height: 14px;
		border-radius: 999px;
		background: inherit;
		transform: translateX(-50%);
	}

	.entry--beta .entry__bar {
		background: #e0a526;
	}

	.entry--alpha .entry__bar {
		background: var(--ui-danger);
	}

	.entry__file {
		margin: -6px 0 -6px auto;
	}

	.entry__main {
		flex: 1;
		min-width: 0;
	}

	.entry__head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
		margin-bottom: 6px;
	}

	.entry__title {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 16px;
		font-weight: 700;
	}

	.entry__type {
		padding: 1px 8px;
		border-radius: 6px;
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
		font-size: 11px;
		font-weight: 600;
	}

	.entry__type--beta {
		background: color-mix(in srgb, #e0a526 16%, transparent);
		color: #e0a526;
	}

	.entry__type--alpha {
		background: color-mix(in srgb, var(--ui-danger) 14%, transparent);
		color: var(--ui-danger);
	}

	.entry__date {
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.none {
		margin: 0;
		color: var(--ui-text-muted);
		font-size: 13px;
		font-style: italic;
	}

	.md {
		color: var(--ui-text);
		font-size: 13px;
		line-height: 1.6;
		overflow-wrap: anywhere;
	}

	.md :global(h1),
	.md :global(h2),
	.md :global(h3),
	.md :global(h4) {
		margin: 0.9em 0 0.4em;
		color: var(--ui-text-strong);
		font-size: 14px;
		line-height: 1.3;
	}

	.md :global(:first-child) {
		margin-top: 0;
	}

	.md :global(p) {
		margin: 0 0 0.6em;
	}

	.md :global(a) {
		color: var(--ui-accent);
		text-decoration: none;
		cursor: pointer;
	}

	.md :global(a:hover) {
		text-decoration: underline;
	}

	.md :global(img) {
		max-width: 100%;
		height: auto;
		border-radius: 8px;
	}

	.md :global(ul),
	.md :global(ol) {
		margin: 0 0 0.6em;
		padding-left: 1.3em;
	}

	.md :global(code) {
		padding: 1px 5px;
		border-radius: 5px;
		background: var(--ui-field);
		font-size: 0.92em;
	}

	.md :global(pre) {
		padding: 10px 12px;
		overflow-x: auto;
		border-radius: 8px;
		background: var(--ui-field);
	}

	.md :global(pre code) {
		padding: 0;
		background: transparent;
	}

	.md :global(blockquote) {
		margin: 0 0 0.6em;
		padding: 4px 12px;
		border-radius: 8px;
		background: var(--ui-field);
		color: var(--ui-text-soft);
	}

	.md :global(hr) {
		height: 0;
		margin: 0.8em 0;
		border: 0;
	}

	.md :global(iframe) {
		display: none;
	}
</style>
