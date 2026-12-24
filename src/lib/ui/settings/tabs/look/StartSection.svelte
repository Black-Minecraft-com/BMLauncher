<script lang="ts">
	import { onMount } from 'svelte';
	import { Boxes, Compass, House, RefreshCw, Server } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import SourceSwitch from '#lib/ui/catalog/SourceSwitch.svelte';
	import { library } from '#lib/ui/library.svelte.ts';
	import Select from '#lib/ui/Select.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import { setStartPage, startPage, type StartCatalogType } from '#lib/ui/startPage.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';

	const START_OPTIONS = [
		{ id: 'home' as const, label: 'settings.start.home', desc: 'settings.start.homeDesc', icon: House },
		{ id: 'instances' as const, label: 'settings.start.instances', desc: 'settings.start.instancesDesc', icon: Boxes },
		{ id: 'catalog' as const, label: 'settings.start.catalog', desc: 'settings.start.catalogDesc', icon: Compass },
		{ id: 'servers' as const, label: 'settings.start.servers', desc: 'settings.start.serversDesc', icon: Server }
	];
	const startTabOptions = $derived([
		{ value: 'all', label: t('instances.all') },
		{ value: 'favorites', label: t('instances.favorites') },
		...library.categories.map((c) => ({ value: `cat:${c.categoryId}`, label: c.emoji ? `${c.emoji} ${c.label}` : c.label }))
	]);
	const startTypeOptions = $derived([
		{ value: 'mod', label: t('nav.mods') },
		{ value: 'modpack', label: t('nav.modpacks') },
		{ value: 'resourcepack', label: t('nav.resourcepacks') },
		{ value: 'shader', label: t('nav.shaders') },
		{ value: 'datapack', label: t('nav.datapacks') }
	]);

	onMount(() => void library.refresh());
</script>

<SettingsGroup title={t('settings.start.title')} hint={t('settings.start.hint')}>
	<div class="starts" role="radiogroup" aria-label={t('settings.start.title')}>
		{#each START_OPTIONS as o (o.id)}
			{@const Icon = o.icon}
			<button
				type="button"
				class="start-card"
				class:start-card--on={startPage.value.id === o.id}
				role="radio"
				aria-checked={startPage.value.id === o.id}
				onclick={() => setStartPage({ id: o.id })}
			>
				<span class="start-card__icon"><Icon size={18} /></span>
				<span class="start-card__name">{t(o.label)}</span>
				<span class="start-card__desc">{t(o.desc)}</span>
			</button>
		{/each}
	</div>
	{#if startPage.value.id === 'instances'}
		<div class="start-row">
			<div class="start-sub">
				<Select value={startPage.value.tab} label={t('settings.start.tab')} options={startTabOptions} onchange={(v: string) => setStartPage({ tab: v })} />
			</div>
			<button type="button" class="ui-icon-btn" aria-label={t('settings.start.refresh')} use:tip={t('settings.start.refresh')} onclick={() => void library.refresh()}>
				<RefreshCw size={15} />
			</button>
		</div>
	{:else if startPage.value.id === 'catalog'}
		<div class="start-sub">
			<SourceSwitch value={startPage.value.source} onpick={(next) => setStartPage({ source: next })} />
		</div>
		<div class="start-sub">
			<Select value={startPage.value.type} label={t('settings.start.type')} options={startTypeOptions} onchange={(v: string) => setStartPage({ type: v as StartCatalogType })} />
		</div>
	{/if}
</SettingsGroup>

<style>
	.starts {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 8px;
		margin-top: 10px;
		max-width: 520px;
	}

		.start-card {
			display: grid;
			grid-template-columns: auto 1fr;
			gap: 2px 10px;
			align-items: center;
			padding: 12px;
			border: 0;
			border-radius: var(--ui-radius-lg);
			background: var(--ui-field);
			color: var(--ui-text-soft);
			font: inherit;
			text-align: left;
			cursor: pointer;
			box-shadow: inset 0 0 0 2px transparent;
			transition: box-shadow 0.15s ease;
		}

		.start-card:hover {
			box-shadow: inset 0 0 0 2px color-mix(in srgb, var(--ui-accent) 40%, transparent);
		}

		.start-card--on,
		.start-card--on:hover {
			box-shadow: inset 0 0 0 2px var(--ui-accent);
			color: var(--ui-accent);
		}

		.start-card__icon {
			grid-row: span 2;
			display: grid;
			place-items: center;
			width: 34px;
			height: 34px;
			border-radius: 10px;
			background: var(--ui-accent-tint);
			color: var(--ui-accent);
		}

		.start-card__name {
			color: var(--ui-text-strong);
			font-size: 13px;
			font-weight: 600;
		}

		.start-card__desc {
			color: var(--ui-text-muted);
			font-size: 11px;
			line-height: 1.4;
		}

		.start-row {
			display: flex;
			align-items: flex-end;
			gap: 8px;
		}

		.start-sub {
			width: 100%;
			max-width: 240px;
			margin-top: 16px;
		}
</style>
