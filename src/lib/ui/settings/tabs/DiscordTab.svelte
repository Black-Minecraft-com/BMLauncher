<script lang="ts">
	import { Eye, EyeOff, Tv } from '@lucide/svelte';
	import { t } from '#lib/i18n/index.svelte.ts';
	import type { HomePersistDto } from '#lib/packages/home/index.ts';
	import type { SettingsHome } from '#lib/ui/settings/settingsHome.svelte.ts';
	import { streamer } from '#lib/ui/streamer.svelte.ts';
	import Switch from '#lib/ui/Switch.svelte';
	import SettingsGroup from './SettingsGroup.svelte';

	let { settings, home }: { settings: SettingsHome; home: HomePersistDto } = $props();
</script>

<div class="panic" class:panic--on={streamer.on}>
	<span class="panic__icon" aria-hidden="true">{#if streamer.on}<EyeOff size={22} />{:else}<Tv size={22} />{/if}</span>
	<span class="panic__text">
		<span class="panic__title">{t(streamer.on ? 'settings.discord.panicOn' : 'settings.discord.panicOff')}</span>
		<span class="panic__hint">{t(streamer.on ? 'settings.discord.panicOnHint' : 'settings.discord.streamerOff')}</span>
	</span>
	<button type="button" class="ui-btn panic__btn" class:ui-btn--accent={!streamer.on} class:ui-ears={!streamer.on} onclick={() => settings.setStreamer(!streamer.on)}>
		{#if !streamer.on}<span class="ui-ears__skin" aria-hidden="true"></span>{/if}
		{#if streamer.on}<Eye size={16} /> {t('settings.discord.panicShow')}{:else}<EyeOff size={16} /> {t('settings.discord.panicHide')}{/if}
	</button>
</div>

<SettingsGroup title={t('settings.discord.title')}>
	<Switch
		checked={!home.discordRichPresenceDisabled}
		onchange={(v) => settings.save({ discordRichPresenceDisabled: !v, discordAsk: false })}
		hint={t('settings.discord.hint')}
	>
		{t('settings.discord.show')}
	</Switch>
	<Switch
		checked={!!home.discordShowLauncherVersion}
		disabled={home.discordRichPresenceDisabled}
		onchange={(v) => settings.save({ discordShowLauncherVersion: v })}
	>
		{t('settings.discord.launcherVersion')}
	</Switch>
	<Switch
		checked={!!home.discordShowLauncherNick}
		disabled={home.discordRichPresenceDisabled}
		masked={streamer.on}
		hint={streamer.on ? t(home.discordShowLauncherNick ? 'settings.discord.maskedOn' : 'settings.discord.maskedOff') : undefined}
		onchange={(v) => settings.save({ discordShowLauncherNick: v })}
	>
		{t('settings.discord.launcherNick')}
	</Switch>
	<Switch
		checked={!!home.discordShowPlayingVersion}
		disabled={home.discordRichPresenceDisabled}
		onchange={(v) => settings.save({ discordShowPlayingVersion: v })}
	>
		{t('settings.discord.playingVersion')}
	</Switch>
	<Switch
		checked={!!home.discordShowPlayingNick}
		disabled={home.discordRichPresenceDisabled}
		masked={streamer.on}
		hint={streamer.on ? t(home.discordShowPlayingNick ? 'settings.discord.maskedOn' : 'settings.discord.maskedOff') : undefined}
		onchange={(v) => settings.save({ discordShowPlayingNick: v })}
	>
		{t('settings.discord.playingNick')}
	</Switch>
	<Switch
		checked={!!home.discordShowServer}
		disabled={home.discordRichPresenceDisabled}
		masked={streamer.on}
		hint={streamer.on ? t('settings.discord.serverMasked') : undefined}
		onchange={(v) => settings.save({ discordShowServer: v })}
	>
		{t('settings.discord.server')}
	</Switch>
	<Switch
		checked={!!home.discordShowModloaderIcons}
		disabled={home.discordRichPresenceDisabled}
		onchange={(v) => settings.save({ discordShowModloaderIcons: v })}
		hint={t('settings.discord.iconsHint')}
	>
		{t('settings.discord.icons')}
	</Switch>
</SettingsGroup>

<SettingsGroup title={t('settings.tab.game')}>
	<Switch
		checked={!home.hideBmBadge}
		onchange={(v) => settings.save({ hideBmBadge: !v })}
		hint={t('settings.play.bmBadgeHint')}
	>
		{t('settings.play.bmBadge')}
	</Switch>
</SettingsGroup>

<style>
	.panic {
		display: flex;
		align-items: center;
		gap: 14px;
		margin: 4px 6px 0 2px;
		padding: 14px 16px;
		border: 2.5px solid var(--ui-ink);
		border-radius: 18px;
		background: var(--ui-pixel-card);
		box-shadow: 5px 5px 0 var(--ui-ink);
		transform: rotate(-0.6deg);
		transition: background-color 0.2s ease;
	}

	:global(:root.ui-straight) .panic {
		transform: none;
	}

	.panic--on {
		background: color-mix(in srgb, var(--ui-accent) 22%, var(--ui-surface));
	}

	.panic__icon {
		display: grid;
		flex-shrink: 0;
		place-items: center;
		width: 46px;
		height: 46px;
		border: 2.5px solid var(--ui-ink);
		border-radius: 14px;
		background: var(--ui-accent);
		box-shadow: 3px 3px 0 var(--ui-ink);
		color: var(--ui-on-accent);
		transform: rotate(-5deg);
	}

	:global(:root.ui-straight) .panic__icon {
		transform: none;
	}

	.panic__text {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 3px;
		min-width: 0;
	}

	.panic__title {
		color: var(--ui-text-strong);
		font-size: 15px;
		font-weight: 800;
	}

	.panic__hint {
		color: var(--ui-text-soft);
		font-size: 12.5px;
		line-height: 1.45;
	}

	.panic__btn {
		flex-shrink: 0;
		padding: 10px 16px;
		font-size: 14px;
		font-weight: 800;
	}
</style>
