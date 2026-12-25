import { createDiscordPresenceCoordinator } from '#lib/packages/discord/index.ts';
import { createHomeScreen, normalizeDiscordPresencePrefs, type HomePersistDto } from '#lib/packages/home/index.ts';
import { getCachedVersionCatalog, setCachedVersionCatalog } from '#lib/versionCatalogSession.ts';
import { errorText } from '../describe.ts';

export class HomePrefs {
	value = $state<HomePersistDto>({ nicks: [], selectedNick: null, selectedVersionId: null });
	installedIds = $state(new Set<string>());
	ready = $state(false);
	catalogError = $state<string | null>(null);
	latest = $state<string | null>(null);
	actionError = $state<string | null>(null);
	readonly screen = createHomeScreen();
	#discord = createDiscordPresenceCoordinator();

	async load() {
		try {
			this.value = normalizeDiscordPresencePrefs(await this.screen.loadPersist());
		} catch (e) {
			this.actionError = errorText(e);
		}
	}

	async save() {
		try {
			await this.screen.savePersist($state.snapshot(this.value));
			await this.#discord.sync().catch(() => {});
		} catch (e) {
			this.actionError = errorText(e);
		}
	}

	async answerDiscord(show: boolean) {
		await this.load();
		this.value.discordAsk = false;
		this.value.discordRichPresenceDisabled = !show;
		await this.save();
	}

	async refreshInstalled() {
		try {
			this.installedIds = new Set(await this.screen.installedVersionIds());
		} catch {
			this.installedIds = new Set();
		}
	}

	async warmCatalog() {
		const cached = getCachedVersionCatalog();
		if (cached?.versions.length) {
			this.latest = cached.latestRelease ?? null;
			return;
		}
		try {
			const catalog = await this.screen.loadVersionCatalog(false);
			setCachedVersionCatalog(catalog);
			this.latest = catalog.latestRelease ?? null;
		} catch (e) {
			this.catalogError = errorText(e);
		}
	}

	async attempt(task: () => Promise<unknown>) {
		this.actionError = null;
		try {
			await task();
		} catch (e) {
			this.actionError = errorText(e);
		}
	}
}
