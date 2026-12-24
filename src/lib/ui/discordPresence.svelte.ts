import { t } from '#lib/i18n/index.svelte.ts';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';

class DiscordPresenceTexts {
	private last = '';

	sync() {
		if (!isTauriAvailable()) return;
		const texts = {
			inLauncher: t('discord.presence.inLauncher'),
			playing: t('discord.presence.playing'),
			version: t('discord.presence.version'),
			nick: t('discord.presence.nick'),
			server: t('discord.presence.server'),
			privateServer: t('discord.presence.privateServer'),
			download: t('discord.presence.download')
		};
		const key = JSON.stringify(texts);
		if (key === this.last) return;
		this.last = key;
		void invoke('discord_presence_texts', { texts }).catch(() => (this.last = ''));
	}
}

export const discordPresenceTexts = new DiscordPresenceTexts();
