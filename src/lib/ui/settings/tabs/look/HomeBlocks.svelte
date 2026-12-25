<script lang="ts">
	import { Eye, EyeOff, Server } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { homeServers, setHomeServersHidden } from '#lib/ui/home/homeBlocks.svelte.ts';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';
	import { tip } from '#lib/ui/tooltip.ts';

	const word = $derived(t(homeServers.hidden ? 'settings.homeBlocks.show' : 'settings.homeBlocks.hide'));
</script>

<SettingsGroup title={t('settings.homeBlocks.title')} hint={t('settings.homeBlocks.hint')}>
	<div class="row" class:row--hidden={homeServers.hidden}>
		<Server size={18} strokeWidth={1.8} />
		<span class="row__label">{t('home.servers')}</span>
		<button type="button" class="ui-icon-btn" aria-label={word} use:tip={{ text: word, side: 'top' }} onclick={() => setHomeServersHidden(!homeServers.hidden)}>
			{#if homeServers.hidden}<EyeOff size={16} />{:else}<Eye size={16} />{/if}
		</button>
	</div>
</SettingsGroup>

<style>
	.row {
		display: flex;
		align-items: center;
		gap: 10px;
		max-width: 420px;
		margin-top: 10px;
		padding: 6px 8px 6px 14px;
		border-radius: 12px;
		background: var(--ui-surface);
		color: var(--ui-text);
	}

	.row__label {
		flex: 1;
		min-width: 0;
	}

	.row--hidden .row__label,
	.row--hidden > :global(svg) {
		opacity: 0.45;
	}
</style>
