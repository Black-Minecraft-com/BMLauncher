<script lang="ts">
	import { FileText, Folder, FolderOpen, SlidersHorizontal } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { openFolder } from '../../folders.ts';
	import { openInstanceSettings } from '../../instance/instanceSettingsState.svelte.ts';
	import Menu from '../../Menu.svelte';
	import { tip } from '../../tooltip.ts';
	import type { HomeScreenState } from './homeScreen.svelte.ts';

	let { home }: { home: HomeScreenState } = $props();

	const heroRow = $derived(home.hero.row);
	const reveal = (task: () => Promise<unknown>) => home.prefs.attempt(task);
</script>

<div class="hero__tools">
	{#if heroRow}
		{@const settingsRow = heroRow}
		<button type="button" class="ui-icon-btn" aria-label={t('instance.tab.settings')} use:tip={{ text: t('instance.tab.settings'), side: 'top' }} onclick={() => openInstanceSettings(settingsRow.rowId)}>
			<SlidersHorizontal size={16} />
		</button>
	{/if}
	<Menu label={t('folders.title')} icon={Folder} onopen={() => void home.folders.load()}>
		{#snippet children(close)}
			{#if heroRow}
				<button
					type="button"
					class="menu-item"
					onclick={() => (close(), reveal(() => openFolder.instance(heroRow!.rowId)))}
				>
					<FolderOpen size={15} /> {t('folders.instance')}
				</button>
				{#each home.folders.quick as f (f.name)}
					<button
						type="button"
						class="menu-item menu-item--sub"
						onclick={() => (close(), reveal(() => openFolder.instance(heroRow!.rowId, f.name)))}
					>
						{t(f.key)}
					</button>
				{/each}
				<div class="menu-sep"></div>
			{/if}
			<button type="button" class="menu-item" onclick={() => (close(), reveal(openFolder.minecraft))}>
				<Folder size={15} /> {t('folders.minecraft')}
			</button>
			<button type="button" class="menu-item" onclick={() => (close(), reveal(openFolder.launcher))}>
				<Folder size={15} /> {t('folders.launcher')}
			</button>
			<button type="button" class="menu-item" onclick={() => (close(), reveal(openFolder.logs))}>
				<FileText size={15} /> {t('folders.logs')}
			</button>
		{/snippet}
	</Menu>
</div>

<style>
	.hero__tools {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 4px;
	}
</style>
