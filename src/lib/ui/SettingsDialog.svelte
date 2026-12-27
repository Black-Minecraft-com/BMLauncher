<script lang="ts">
	import { onMount } from 'svelte';
	import { PawPrint } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import AboutTab from '#lib/ui/about/AboutTab.svelte';
	import BackupSettings from '#lib/ui/backups/BackupSettings.svelte';
	import Modal from '#lib/ui/Modal.svelte';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { JavaRuntimes } from '#lib/ui/settings/javaRuntimes.svelte.ts';
	import { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import { settingsNews } from '#lib/ui/settings/SettingsNews.svelte.ts';
	import DiscordTab from '#lib/ui/settings/tabs/DiscordTab.svelte';
	import GameTab from '#lib/ui/settings/tabs/GameTab.svelte';
	import JavaRemoveConfirm from '#lib/ui/settings/tabs/java/JavaRemoveConfirm.svelte';
	import JavaTab from '#lib/ui/settings/tabs/JavaTab.svelte';
	import LauncherTab from '#lib/ui/settings/tabs/LauncherTab.svelte';
	import LaunchTab from '#lib/ui/settings/tabs/LaunchTab.svelte';
	import LookTab from '#lib/ui/settings/tabs/LookTab.svelte';
	import NetworkTab from '#lib/ui/settings/tabs/NetworkTab.svelte';
	import { SECTIONS, TABS } from '#lib/ui/settings/tabs/sections.ts';
	import UpdateSettings from '#lib/ui/settings/UpdateSettings.svelte';
	import { closeSettings, settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import { storage } from '#lib/ui/storage/storage.svelte.ts';
	import { tip } from '#lib/ui/tooltip.ts';

	const settings = new SettingsHome();
	const java = new JavaRuntimes(settings);

	const home = $derived(settings.home);
	const tab = $derived(settingsDialog.tab);
	const sections = $derived(SECTIONS[tab] ?? null);
	const sec = $derived(sections ? (sections.find((x) => x.id === settingsDialog.section[tab]) ?? sections[0]).id : '');

	function tryClose() {
		if (!storage.moving) closeSettings();
	}

	onMount(() => java.watch());

	onMount(() => {
		void settings.load().then(() => java.load());
	});
</script>

<Modal title={t('nav.settings')} onclose={tryClose} huge>
	<div class="page">
		<nav class="tabs" aria-label={t('settings.sections')}>
			{#each TABS as x (x.id)}
				{@const news = settingsNews.hint(x.id)}
				<button type="button" class="tab" class:tab--active={tab === x.id} class:fresh={!!news} use:tip={{ text: news, side: 'bottom' }} onclick={() => (settingsDialog.tab = x.id)}>
					{#if x.id === 'about'}<PawPrint size={14} />{/if}{t(x.label)}
				</button>
			{/each}
		</nav>

		{#if settings.error}
			<div class="ui-error" role="alert">{settings.error}<ProxyFix text={settings.error} /></div>
		{/if}

		<div class="scroll">
			{#if !home}
				<p class="muted">{t('settings.loading')}</p>
			{:else}
				<div class="split">
					{#if sections}
						<nav class="side" aria-label={t('settings.subsections')}>
							{#each sections as x (x.id)}
								{@const Icon = x.icon}
								{@const news = settingsNews.hint(tab, x.id)}
								<button
									type="button"
									class="side__item"
									class:side__item--active={sec === x.id}
									class:fresh={!!news}
									aria-label={t(x.label)}
									aria-current={sec === x.id ? 'page' : undefined}
									use:tip={{ text: news ? t(x.label) + ' · ' + news : t(x.label), side: 'right' }}
									onclick={() => (settingsDialog.section[tab] = x.id)}
								>
									<Icon size={19} />
								</button>
							{/each}
						</nav>
					{/if}
					<div class="split__body">
						{#if tab === 'look'}
							<LookTab {sec} {settings} />
						{:else if tab === 'launcher'}
							<LauncherTab {sec} {settings} {home} />
						{:else if tab === 'game'}
							<GameTab {sec} {settings} {home} />
						{:else if tab === 'backups'}
							<BackupSettings />
						{:else if tab === 'java'}
							<JavaTab {sec} {java} {settings} {home} />
						{:else if tab === 'launch'}
							<LaunchTab {sec} {settings} {home} />
						{:else if tab === 'network'}
							<NetworkTab {sec} {settings} {home} />
						{:else if tab === 'discord'}
							<DiscordTab {settings} {home} />
						{:else if tab === 'updates'}
							<UpdateSettings />
						{:else if tab === 'about'}
							<AboutTab {sec} />
						{/if}
					</div>
				</div>
			{/if}
		</div>
	</div>
</Modal>

<JavaRemoveConfirm {java} />

<style>
	.page {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		min-height: 0;
	}

	.tabs {
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		gap: 4px;
	}

	.tab {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 6px 12px;
		border: 0;
		border-radius: 8px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	.tab:hover {
		color: var(--ui-text-strong);
	}

	.fresh { position: relative; }
	.fresh::after {
		content: '';
		position: absolute;
		right: 2px;
		top: 2px;
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--ui-accent);
		box-shadow: 0 0 0 2px var(--ui-surface);
	}

	.tab--active,
	.tab--active:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-weight: 700;
	}

	.scroll {
		flex: 1;
		min-height: 0;
		margin: -6px 0 0 -8px;
		overflow-y: auto;
		padding: 6px 8px 8px 8px;
	}

	.split {
		display: flex;
		gap: 18px;
		align-items: flex-start;
		min-height: 100%;
	}

	.split__body {
		display: flex;
		flex: 1;
		flex-direction: column;
		align-self: stretch;
		min-width: 0;
	}

	.side {
		position: sticky;
		top: 0;
		display: flex;
		flex-direction: column;
		flex-shrink: 0;
		gap: 4px;
		padding-right: 12px;
		border-right: 1px solid var(--ui-border, rgb(127 127 127 / 0.18));
	}

	.side__item {
		display: grid;
		place-items: center;
		width: 40px;
		height: 40px;
		padding: 0;
		border: 0;
		border-radius: 10px;
		background: transparent;
		color: var(--ui-text-soft);
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease,
			transform 0.15s ease;
	}

	.side__item:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.side__item:active {
		transform: scale(0.92);
	}

	.side__item--active,
	.side__item--active:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
		font-weight: 700;
	}

	.muted {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}
</style>
