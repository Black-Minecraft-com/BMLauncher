<script lang="ts">
	import { onMount, setContext } from 'svelte';
	import { X } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import AboutTab from '#lib/ui/about/AboutTab.svelte';
	import BackupSettings from '#lib/ui/backups/BackupSettings.svelte';
	import MacClose from '#lib/ui/MacClose.svelte';
	import Modal from '#lib/ui/Modal.svelte';
	import { MAC } from '#lib/ui/platform.ts';
	import { APP_NAME } from '#lib/ui/nav.ts';
	import ProxyFix from '#lib/ui/ProxyFix.svelte';
	import { JavaRuntimes } from '#lib/ui/settings/javaRuntimes.svelte.ts';
	import { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import { settingsNews } from '#lib/ui/settings/SettingsNews.svelte.ts';
	import GameTab from '#lib/ui/settings/tabs/GameTab.svelte';
	import JavaRemoveConfirm from '#lib/ui/settings/tabs/java/JavaRemoveConfirm.svelte';
	import JavaTab from '#lib/ui/settings/tabs/JavaTab.svelte';
	import LauncherTab from '#lib/ui/settings/tabs/LauncherTab.svelte';
	import LookTab from '#lib/ui/settings/tabs/LookTab.svelte';
	import ResourcesTab from '#lib/ui/settings/tabs/ResourcesTab.svelte';
	import SandboxTab from '#lib/ui/settings/tabs/SandboxTab.svelte';
	import SyncTab from '#lib/ui/settings/tabs/SyncTab.svelte';
	import NetworkTab from '#lib/ui/settings/tabs/NetworkTab.svelte';
	import { GROUPS, pageOf, type SettingsPage } from '#lib/ui/settings/tabs/sections.ts';
	import { closeSettings, settingsDialog } from '#lib/ui/settingsState.svelte.ts';
	import { storage } from '#lib/ui/storage/storage.svelte.ts';

	const settings = new SettingsHome();
	const java = new JavaRuntimes(settings);

	const home = $derived(settings.home);
	const page = $derived(pageOf(settingsDialog.tab, settingsDialog.section[settingsDialog.tab]));

	function open(next: SettingsPage) {
		const [first] = next.parts;
		settingsDialog.tab = first.tab;
		settingsDialog.section[first.tab] = first.sec;
	}

	function fresh(p: SettingsPage): boolean {
		return p.parts.some((x) => !!settingsNews.hint(x.tab, x.sec));
	}

	function arrive(node: HTMLElement, part: { tab: string; sec: string }) {
		if (part === page.parts[0] || settingsDialog.tab !== part.tab || settingsDialog.section[settingsDialog.tab] !== part.sec) return;
		requestAnimationFrame(() => node.scrollIntoView());
	}

	function tryClose() {
		if (!storage.moving) closeSettings();
	}

	setContext('settings-page', () => t(page.label));

	onMount(() => java.watch());

	onMount(() => {
		if (document.documentElement.dataset.pad) {
			document.querySelector<HTMLElement>('[data-pad-settings-page] .tab--active')?.focus();
		}
		void settings.load().then(() => java.load());
	});
</script>

<Modal title={t('nav.settings')} onclose={tryClose} huge bare>
	<div class="page" data-pad-settings-page>
		<nav class="menu" aria-label={t('settings.sections')}>
			{#if MAC}<div class="mac"><MacClose onclick={tryClose} /></div>{/if}
			<div class="list">
			{#each GROUPS as g (g.label)}
				<h3>{t(g.label)}</h3>
				{#each g.pages as p (p.id)}
					{@const Icon = p.icon}
					<button type="button" class="tab" class:tab--active={page === p} class:fresh={fresh(p)} aria-current={page === p ? 'page' : undefined} onclick={() => open(p)}>
						<Icon size={17} /><span>{t(p.label)}</span>
					</button>
				{/each}
			{/each}
			</div>
			<p class="version">{APP_NAME} {__APP_VERSION__}</p>
		</nav>

		<div class="body">
			<header>
				<h2>{t(page.label)}</h2>
				{#if !MAC}<button type="button" class="ui-icon-btn" aria-label={t('common.close')} onclick={tryClose}><X size={16} /></button>{/if}
			</header>

			{#if settings.error}
				<div class="ui-error" role="alert">{settings.error}<ProxyFix text={settings.error} /></div>
			{/if}

			{#key page.id}
				<div class="scroll">
					{#if !home}
						<p class="muted">{t('settings.loading')}</p>
					{:else}
						{#each page.parts as part (part.tab + part.sec)}
							{@const sec = part.sec}
							<div use:arrive={part}>
								{#if part.tab === 'look'}
									<LookTab {sec} />
								{:else if part.tab === 'game'}
									<GameTab {sec} {settings} {home} />
								{:else if part.tab === 'sync'}
									<SyncTab />
								{:else if part.tab === 'resources'}
									<ResourcesTab {sec} {settings} {home} />
								{:else if part.tab === 'backups'}
									<BackupSettings />
								{:else if part.tab === 'java'}
									<JavaTab {sec} {java} {settings} {home} />
								{:else if part.tab === 'sandbox'}
									<SandboxTab />
								{:else if part.tab === 'network'}
									<NetworkTab {sec} {settings} {home} />
								{:else if part.tab === 'launcher'}
									<LauncherTab {sec} {settings} {home} />
								{:else}
									<AboutTab {sec} />
								{/if}
							</div>
						{/each}
					{/if}
				</div>
			{/key}
		</div>
	</div>
</Modal>

<JavaRemoveConfirm {java} />

<style>
	.page {
		display: flex;
		flex: 1;
		min-height: 0;
	}

	.menu {
		display: flex;
		flex-direction: column;
		flex-shrink: 0;
		width: 244px;
		background: var(--ui-rail);
	}

	.list {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 1px;
		min-height: 0;
		padding: 14px 14px 10px;
		overflow-y: auto;
	}

	.version {
		flex-shrink: 0;
		margin: 0;
		padding: 10px 14px 14px;
		color: var(--ui-text-muted);
		font-size: 12px;
	}

	.mac {
		padding: 16px 18px 0;
	}

	h3 {
		margin: 16px 0 5px;
		color: var(--ui-text-muted);
		font-family: inherit;
		font-size: 11.5px;
		font-weight: 700;
		letter-spacing: 0.04em;
		text-transform: uppercase;
	}

	h3:first-child {
		margin-top: 4px;
	}

	.tab {
		position: relative;
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 10px;
		min-height: 34px;
		padding: 5px 10px;
		border: 0;
		border-radius: 10px;
		background: transparent;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13.5px;
		font-weight: 600;
		line-height: 1.25;
		text-align: left;
		cursor: pointer;
		transition:
			background-color 0.15s ease,
			color 0.15s ease;
	}

	.tab span {
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.tab :global(svg) {
		flex-shrink: 0;
	}

	.tab:hover {
		background: var(--ui-surface-hover);
		color: var(--ui-text-strong);
	}

	.tab--active,
	.tab--active:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
	}

	.fresh::after {
		content: '';
		position: absolute;
		right: 10px;
		top: 14px;
		width: 6px;
		height: 6px;
		border-radius: 50%;
		background: var(--ui-accent);
	}

	.body {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 16px;
		min-width: 0;
		min-height: 0;
		padding: 18px 22px 0 28px;
	}

	header {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		min-height: 32px;
	}

	h2 {
		margin: 0;
		color: var(--ui-text-strong);
		font-size: 21px;
	}

	.scroll {
		flex: 1;
		min-height: 0;
		margin: 0 -10px 0 -8px;
		overflow-y: auto;
		padding: 2px 14px 22px 8px;
	}

	.scroll > div + div,
	.scroll :global(.settings-group + .settings-group),
	.scroll :global(.settings-group + .group),
	.scroll :global(.settings-group + div:has(> .settings-group)),
	.scroll :global(.group + .settings-group),
	.scroll :global(.panic + .settings-group),
	.scroll :global(.group + .group) {
		margin-top: 26px;
	}

	.scroll :global(.pixel + .group),
	.scroll :global(.pixel + .settings-group) {
		margin-top: 16px;
	}

	.scroll :global(.settings-group),
	.scroll :global(.group) {
		padding: 0;
	}

	.scroll :global(.title),
	.scroll :global(.group__title) {
		margin-bottom: 8px;
		font-size: 16px;
		font-weight: 800;
	}

	.scroll :global(.title + .hint) {
		margin: 0 0 12px;
	}

	.scroll :global(.switch) {
		padding: 12px 0;
	}

	.muted {
		margin: 6px 0 0;
		color: var(--ui-text-muted);
		font-size: 12px;
		line-height: 1.5;
	}
</style>
