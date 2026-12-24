<script lang="ts">
	import { t as tr } from '#lib/i18n/index.svelte.ts';
	import { navigateApp } from '#lib/navigateApp.ts';
	import PixelSays from '#lib/ui/PixelSays.svelte';
	import ShaderHelp from '#lib/ui/ShaderHelp.svelte';
	import { displayName } from '#lib/ui/home/describe.ts';
	import ProjectView from '../ProjectView.svelte';
	import type { Hit, ProjectType } from '../types.ts';
	import type { CatalogScreenState } from './catalogScreen.svelte.ts';

	let { screen, hit, onclose }: { screen: CatalogScreenState; hit: Hit; onclose?: (type: ProjectType) => void } = $props();

	const { installer, places, search, target, viewer } = $derived(screen);
	const pinned = $derived(screen.options.pinned);
	const rowLocked = $derived(installer.locked);
	const selectedRow = $derived(target.row);
	const installed = $derived(target.installed);
</script>

<ProjectView
	projectId={hit.projectId}
	{hit}
	state={installer.cardState(hit)}
	installedVersion={installed.get(hit.projectId)?.versionId ?? null}
	target={viewer.installTarget}
	oninstall={() => places.install(hit)}
	oninstallversion={(v) => installer.install(hit, v)}
	onremove={rowLocked ? undefined : () => (installer.removing = hit)}
	onopen={() => (pinned ? onclose?.(search.type) : navigateApp('/instances'))}
	onback={() => viewer.close()}
	onfilter={(kind, id) => screen.pickFilter(kind, id)}
	onplay={selectedRow ? () => screen.play() : undefined}
	playing={screen.launcher.busy}
	targetName={!search.isPack && selectedRow ? displayName(selectedRow) : null}
	askWhere={places.matters && !!viewer.versions && !viewer.fits}
	onchangetarget={places.matters ? () => places.ask(hit) : undefined}
	disabled={viewer.noFit || (pinned && rowLocked)}
	fixed={pinned}
>
	{#snippet notice()}
		{#if pinned && rowLocked}
			<PixelSays>{tr('catalog.pixel.locked')}</PixelSays>
		{:else if viewer.noFit && selectedRow}
			<PixelSays>{tr('catalog.pixel.noFit', { name: displayName(selectedRow) })}</PixelSays>
		{/if}
		{#if viewer.shaderNeedsMod && selectedRow}
			<ShaderHelp
				rowId={selectedRow.rowId}
				instance={displayName(selectedRow)}
				place="catalog"
				chosen={installed.has(hit.projectId)}
				onfixed={() => void target.refreshInstalled()}
			/>
		{/if}
	{/snippet}
</ProjectView>
