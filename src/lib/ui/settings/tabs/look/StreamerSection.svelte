<script lang="ts">
	import { Eye, EyeOff } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import { library } from '#lib/ui/library.svelte.ts';
	import { streamer } from '#lib/ui/streamer.svelte.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import SettingsGroup from '#lib/ui/settings/tabs/SettingsGroup.svelte';

	let { onchange }: { onchange: (on: boolean) => void } = $props();
</script>

<SettingsGroup title={t('settings.streamer.title')}>
	<Switch checked={streamer.on} {onchange} hint={t('settings.streamer.hint')}>
		{t('settings.streamer.toggle')}
	</Switch>
	<div class="streamer" class:streamer--on={streamer.on} aria-hidden="true">
		<span class="streamer__icon">
			{#if streamer.on}<EyeOff size={15} />{:else}<Eye size={15} />{/if}
		</span>
		<span class="streamer__nick nick">{library.account?.name ?? 'Steve'}</span>
		<span class="streamer__label">{t(streamer.on ? 'settings.streamer.hidden' : 'settings.streamer.visible')}</span>
	</div>
</SettingsGroup>

<style>
	.streamer {
		display: flex;
		align-items: center;
		gap: 10px;
		margin-top: 10px;
		padding: 10px 14px;
		border-radius: var(--ui-radius);
		background: var(--ui-field);
		box-shadow: var(--ui-field-shadow);
		color: var(--ui-text-muted);
		font-size: 13px;
		transition:
			background-color 0.25s ease,
			color 0.25s ease;
	}

	.streamer--on {
		background: var(--ui-accent-tint);
		color: var(--ui-accent);
	}

	.streamer__icon {
		display: inline-flex;
	}

	.streamer__nick {
		color: var(--ui-text-strong);
		font-weight: 600;
	}

	.streamer__label {
		margin-left: auto;
		font-size: 12px;
	}
</style>
