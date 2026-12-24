<script lang="ts">
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import LoaderNeedNotice from '../LoaderNeedNotice.svelte';
	import { loaderName, type ContentUpdates } from '../contentUpdates.svelte.ts';

	let { store, error }: { store: ContentUpdates; error: string | null } = $props();

	const report = $derived(store.report);
	const archived = $derived(report?.items.filter((i) => i.health === 'archived') ?? []);
	const abandoned = $derived(report?.items.filter((i) => i.health === 'abandoned') ?? []);
	const blockedNeed = $derived(
		store.blocked.reduce<(typeof store.blocked)[number]['need'] | null>(
			(best, b) => (!best || b.need.required.localeCompare(best.required, undefined, { numeric: true }) > 0 ? b.need : best),
			null
		)
	);
	const loaderDone = $derived.by(() => {
		const r = store.loaderResult;
		if (!r) return null;
		const name = loaderName(r.loader);
		const version = r.after ?? r.before ?? '';
		return r.after && r.after !== r.before
			? t('updates.pixel.loaderDone', { loader: name, version })
			: t('updates.pixel.loaderSame', { loader: name, version });
	});

	function names(items: { title: string }[]): string {
		const list = [...new Set(items.map((i) => i.title))];
		return list.length > 4 ? `${list.slice(0, 4).join(', ')} ${t('common.more', { n: list.length - 4 })}` : list.join(', ');
	}
</script>

{#if error}<div class="ui-error" role="alert">{error}<ProxyFix text={error} /></div>{/if}
{#if store.error}<div class="ui-error" role="alert">{store.error}<ProxyFix text={store.error} /></div>{/if}

{#if store.failed.length > 0}
	<div class="ui-error" role="alert">
		{t('updates.failedTitle')}
		{#each store.failed as f (f.path)}<div>{t('updates.failedItem', { title: f.title, error: f.error })}</div>{/each}
	</div>
{/if}

{#if blockedNeed && report}
	<LoaderNeedNotice {store} titles={[...new Set(store.blocked.map((b) => b.title))]} need={blockedNeed} game={report.gameVersion} />
{/if}

{#if loaderDone}<PixelSays>{loaderDone}</PixelSays>{/if}
{#if archived.length > 0}<PixelSays>{t('updates.pixel.archived', { names: names(archived) })}</PixelSays>{/if}
{#if abandoned.length > 0}<PixelSays>{t('updates.pixel.abandoned', { names: names(abandoned) })}</PixelSays>{/if}
