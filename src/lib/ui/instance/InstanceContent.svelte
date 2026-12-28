<script lang="ts">
	import { Compass, Gauge } from '@lucide/svelte';
	import { tick, untrack } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import CatalogScreen from '#lib/ui/catalog/CatalogScreen.svelte';
	import CatalogEmpty from '#lib/ui/catalog/CatalogEmpty.svelte';
	import ListSkeleton from '#lib/ui/catalog/ListSkeleton.svelte';
	import type { ProjectType } from '#lib/ui/catalog/types.ts';
	import ConfirmDelete from '#lib/ui/ConfirmDelete.svelte';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import ContentBulkBar from './content/ContentBulkBar.svelte';
	import ContentNotices from './content/ContentNotices.svelte';
	import { ContentModel } from './content/ContentModel.svelte.ts';
	import ContentTable from './content/ContentTable.svelte';
	import ContentToolbar from './content/ContentToolbar.svelte';
	import ModDuplicates from './content/ModDuplicates.svelte';
	import SwitchVersionDialog from './content/SwitchVersionDialog.svelte';
	import BoostDialog from './BoostDialog.svelte';
	import ModDepsDialog from './ModDepsDialog.svelte';
	import type { ContentKind } from './contentUpdates.svelte.ts';
	import { onInstanceContentChanged } from './packWatch.ts';

	let {
		rowId,
		modded,
		initial = null,
		spot = null,
		browsing = $bindable(null),
		folder = $bindable()
	}: { rowId: string; modded: boolean; initial?: ContentKind | null; spot?: { file: string; name: string } | null; browsing?: ContentKind | null; folder?: string } = $props();

	const model = new ContentModel(() => rowId);
	let content = $state<HTMLElement>();
	let lost = $state(false);
	let boosting = $state(false);
	let sought = false;

	const segments = $derived([
		...(modded ? [{ id: 'mod' as ContentKind, label: t('instance.tab.mods') }] : []),
		{ id: 'resourcepack' as ContentKind, label: t('instance.tab.resourcepacks') },
		{ id: 'datapack' as ContentKind, label: t('content.datapacks') },
		{ id: 'shader' as ContentKind, label: t('instance.tab.shaders') }
	]);
	const folderOf: Record<ContentKind, string> = { mod: 'mods', resourcepack: 'resourcepacks', datapack: 'saves', shader: 'shaderpacks' };

	function find() {
		browsing = model.kind;
	}

	function back(type: ProjectType) {
		browsing = null;
		const kind = segments.find((s) => s.id === type)?.id;
		if (kind && kind !== model.kind) model.setKind(kind);
		else void model.load();
		void model.updates.check();
	}

	$effect(() => {
		folder = folderOf[model.kind];
	});

	$effect(() => {
		void rowId;
		untrack(() => {
			model.kind = initial && segments.some((s) => s.id === initial) ? initial : segments[0].id;
			void model.load();
		});
	});

	$effect(() => {
		void rowId;
		untrack(() => void model.groups.load());
	});

	$effect(() => {
		void model.updates.check();
	});

	$effect(() => {
		void model.updates.revision;
		untrack(() => void model.load());
	});

	$effect(() => {
		const file = spot?.file;
		if (!file || sought || model.loading || !content) return;
		const root = content;
		sought = true;
		const here = untrack(() => model.rows.some((r) => r.path === file));
		lost = !here;
		if (!here) return;
		void tick().then(() => {
			const row = root.querySelector<HTMLElement>(`[data-path="${CSS.escape(file)}"]`);
			row?.scrollIntoView({ block: 'center' });
			row?.animate([{ background: 'color-mix(in srgb, var(--ui-accent) 45%, transparent)' }, { background: 'transparent' }], { duration: 2200, easing: 'ease-out' });
		});
	});

	$effect(() => onInstanceContentChanged(rowId, () => void model.load()));
</script>

{#if browsing}
	<CatalogScreen pinned startRow={rowId} startType={browsing} kinds={segments.map((s) => s.id)} onclose={back} />
{:else}
<div class="content" bind:this={content}>
	<Segments items={segments} value={model.kind} label={t('instance.tab.content')} onpick={(k) => model.setKind(k)} />
	<ContentToolbar {model} onfind={find} onboost={() => (boosting = true)} />
	<ContentNotices store={model.updates} error={model.error} />
	{#if lost && spot}<PixelSays>{t('content.goneFile', { name: spot.name })}</PixelSays>{/if}
	{#if model.kind === 'mod'}
		<ModDuplicates {rowId} revision={model.updates.revision} onchanged={() => void model.load()} />
	{/if}

	{#if model.loading && model.rows.length === 0}
		<ListSkeleton count={6} compact />
	{:else if model.rows.length === 0}
		<PixelSays>
			<p class="empty">{t(`content.empty.${model.kind}`)}</p>
			<div class="starts">
				<button type="button" class="ui-btn ui-btn--accent" onclick={find}><Compass size={15} /> {t('content.add')}</button>
				{#if model.kind === 'mod' && !model.locked}
					<button type="button" class="ui-btn" onclick={() => (boosting = true)}><Gauge size={15} /> {t('boost.button')}</button>
				{/if}
			</div>
		</PixelSays>
	{:else if model.visible.length === 0}
		<CatalogEmpty query={model.query} filtered={model.updatesOnly || model.disabledOnly} onclearquery={() => (model.query = '')} />
	{:else}
		<ContentTable {model} />
	{/if}
</div>

<ContentBulkBar {model} />
{/if}

{#if boosting}
	<BoostDialog {rowId} onchanged={() => void model.load()} onclose={() => (boosting = false)} />
{/if}

{#if model.removingMany}
	<ConfirmDelete
		title={t('content.bulk.removeTitle', { n: model.removingMany.length })}
		text={t('content.bulk.removeText')}
		confirmLabel={t('instance.packs.removeYes')}
		onconfirm={() => void model.confirmRemoveMany()}
		onclose={() => (model.removingMany = null)}
	/>
{/if}

{#if model.plan}
	<ModDepsDialog plan={model.plan} working={model.applying} onconfirm={(chosen) => model.confirmPlan(chosen)} onclose={() => (model.plan = null)} />
{/if}

{#if model.switching}
	<SwitchVersionDialog
		{rowId}
		path={model.switching.path}
		title={model.switching.name}
		onswitched={() => model.switched()}
		onclose={() => (model.switching = null)}
	/>
{/if}

{#if model.removing}
	{@const target = model.removing}
	<ConfirmDelete
		title={t('instance.packs.removeTitle', { name: target.name })}
		text={t('instance.packs.removeText')}
		confirmLabel={t('instance.packs.removeYes')}
		onconfirm={() => void model.confirmRemovePack()}
		onclose={() => (model.removing = null)}
	/>
{/if}

<style>
	.content {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 10px;
		min-height: 0;
	}

	.starts {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.empty {
		margin: 0 0 8px;
	}
</style>
