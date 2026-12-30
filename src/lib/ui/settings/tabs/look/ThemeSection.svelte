<script lang="ts">
	import { Monitor, Moon, Sun } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import FurSection from './FurSection.svelte';
	import PaletteSection from './PaletteSection.svelte';
	import Switch from '#lib/ui/Switch.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import { applyStraight, applyTheme, readStraight, readTheme, resolveTheme, type Theme } from '#lib/ui/theme.ts';

	const THEMES = [
		{ id: 'system', label: 'settings.themeSystem', icon: Monitor },
		{ id: 'dark', label: 'settings.themeDark', icon: Moon },
		{ id: 'light', label: 'settings.themeLight', icon: Sun }
	] as const;

	let theme = $state<Theme>(readTheme());
	let tilted = $state(!readStraight());

	function pickTheme(next: Theme) {
		theme = next;
		applyTheme(next);
	}

	function setTilted(on: boolean) {
		tilted = on;
		applyStraight(!on);
	}
</script>

<SettingsGroup title={t('settings.themeTitle')}>
	<div class="themes">
		{#each THEMES as th (th.id)}
			<button type="button" class="theme" class:theme--active={theme === th.id} onclick={() => pickTheme(th.id)}>
				<th.icon size={18} /> {t(th.label)}
			</button>
		{/each}
	</div>
	{#if resolveTheme(theme) === 'dark'}<FurSection />{/if}
	<PaletteSection />
	<Switch checked={tilted} onchange={setTilted} hint={t('settings.tiltHint')}>
		{t('settings.tilt')}
	</Switch>
</SettingsGroup>

<style>
	.themes {
		display: flex;
		gap: 10px;
		margin-top: 8px;
	}

	.theme {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 16px;
		border: 0;
		border-radius: var(--ui-radius);
		background: var(--ui-chip);
		box-shadow: var(--ui-btn-glass);
		transition:
			background-color 0.15s ease,
			color 0.15s ease,
			transform 0.15s ease;
		color: var(--ui-text-soft);
		font: inherit;
		font-size: 13px;
		cursor: pointer;
	}

	.theme:hover {
		background: color-mix(in srgb, var(--ui-chip) 92%, #fff);
		color: var(--ui-text-strong);
	}

	.theme:active {
		transform: scale(0.96);
	}

	.theme--active,
	.theme--active:hover {
		background: var(--ui-accent);
		box-shadow: var(--ui-sticker-small);
		color: var(--ui-on-accent);
	}
</style>
