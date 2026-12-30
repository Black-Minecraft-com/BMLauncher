<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import { BUILD_NAME_MAX } from '#lib/packages/instances/domain/emoji.ts';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import ProxyNotice from '#lib/ui/ProxyNotice.svelte';
	import Segments from '#lib/ui/Segments.svelte';
	import Select from '#lib/ui/Select.svelte';
	import type { CreateInstanceFlow } from './CreateInstanceFlow.svelte.ts';
	import LoaderBuildPicker from './LoaderBuildPicker.svelte';
	import IconChooser from './IconChooser.svelte';
	import { onMount } from 'svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import { newLook } from '#lib/ui/settings/newLook.svelte.ts';

	let { flow }: { flow: CreateInstanceFlow } = $props();

	onMount(() => void newLook.load());

	const loaderItems = $derived(flow.loaders.map((l) => ({ id: l, label: l === 'Vanilla' ? t('versions.vanillaName') : l })));
</script>

<div class="custom">
	<IconChooser composer={flow.icon} oncustomize={() => (flow.editingIcon = true)} />

	<label class="ui-label">
		{t('instances.name')}
		<input class="ui-input" maxlength={BUILD_NAME_MAX} placeholder={flow.autoName} bind:value={flow.name} />
	</label>

	<div class="ui-label">
		{t('versions.loader')}
		<Segments items={loaderItems} value={flow.loader} label={t('versions.loader')} onpick={(l) => flow.pickLoader(l)} />
	</div>

	<div class="ui-label">
		{t('create.gameVersion')}
		<Select
			value={flow.game}
			label={t('create.gameVersion')}
			placeholder={flow.loading ? t('common.loading') : t('instances.noVersions')}
			disabled={flow.loading || flow.games.length === 0}
			options={flow.games.map((g) => ({ value: g, label: g }))}
			onchange={(g) => flow.pickGame(g)}
		/>
	</div>

	{#if flow.loader !== 'Vanilla'}<LoaderBuildPicker choice={flow.build} />{/if}

	<Switch checked={newLook.skipWelcome} disabled={!newLook.ready || newLook.saving} hint={t('newLook.welcomeHint')} onchange={(v) => void newLook.save({ skipWelcome: v })}>
		{t('newLook.welcome')}
	</Switch>

	<ProxyNotice />
	{#if flow.error}<div class="ui-error">{flow.error}<ProxyFix text={flow.error} onretry={flow.versions.length ? undefined : () => void flow.loadVersions()} /></div>{/if}
</div>

<style>
	.custom {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
</style>
