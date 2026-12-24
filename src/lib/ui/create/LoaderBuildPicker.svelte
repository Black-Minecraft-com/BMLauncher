<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.ts';
	import Segments from '#lib/ui/Segments.svelte';
	import Select from '#lib/ui/Select.svelte';
	import type { LoaderChoice, LoaderMode } from './LoaderChoice.svelte.ts';

	let { choice }: { choice: LoaderChoice } = $props();

	const modes = $derived<{ id: LoaderMode; label: string }[]>([
		{ id: 'stable', label: t('create.loaderBuild.stable') },
		{ id: 'latest', label: t('create.loaderBuild.latest') },
		{ id: 'other', label: t('create.loaderBuild.other') }
	]);
</script>

<div class="ui-label">
	{t('create.loaderBuild.title')}
	<Segments items={modes} value={choice.mode} label={t('create.loaderBuild.title')} onpick={(m) => choice.pickMode(m)} />
	{#if choice.mode === 'other'}
		<Select
			value={choice.picked}
			label={t('create.loaderBuild.title')}
			placeholder={choice.loading ? t('common.loading') : t('create.loaderBuild.none')}
			disabled={choice.loading || choice.options.length === 0}
			options={choice.options}
			onchange={(v) => choice.pick(v)}
		/>
	{:else if choice.version}
		<span class="ver">{choice.version}</span>
	{/if}
	{#if choice.error}<span class="ui-error">{choice.error}</span>{/if}
</div>

<style>
	.ver {
		color: var(--ui-text-muted);
		font-size: 12px;
	}
</style>
