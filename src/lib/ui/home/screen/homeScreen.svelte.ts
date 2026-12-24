import { invoke } from '#lib/packages/core-bridge/index.ts';
import { t } from '#lib/i18n/index.svelte.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { InstancesFacade, type InstanceListRowDto } from '#lib/packages/instances/index.ts';
import { playHover } from '../../playHover.svelte.ts';
import { createDialog } from '../../create/createDialog.svelte.ts';
import { downloads } from '../../downloads/downloads.svelte.ts';
import { GameLauncher } from '../../launch.svelte.ts';
import { library } from '../../library.svelte.ts';
import { wantsPlayAfterInstall } from '#lib/ui/afterInstall.ts';
import { showInstallFailure } from '../../trouble/installFailure.ts';
import { recentServers } from '../../servers/recentServers.svelte.ts';
import { logUi } from '../../uiLog.ts';
import { describeVersion, displayName, errorText, formatLastPlayed, splitVersionId } from '../describe.ts';
import { HeroChoice } from './heroChoice.svelte.ts';
import { HeroFolders } from './heroFolders.svelte.ts';
import { HomePrefs } from './homePrefs.svelte.ts';

type RecentServer = (typeof recentServers.list)[number];

export class HomeScreenState {
	readonly prefs = new HomePrefs();
	readonly hero = new HeroChoice(this.prefs);
	readonly launcher = new GameLauncher(() => this.prefs.refreshInstalled());
	readonly nick = $derived(library.account?.name ?? null);
	#instances = new InstancesFacade();
	readonly folders = new HeroFolders(this.hero, this.#instances);
	readonly busy = $derived(!!this.hero.installingId || this.launcher.busy);
	#lastServer = $derived(recentServers.list.reduce<RecentServer | null>((a, b) => (!a || b.lastPlayed > a.lastPlayed ? b : a), null));
	readonly hasServers = $derived(!!this.#lastServer);
	readonly soon = $derived(this.prefs.ready && !!this.nick && library.rows.length < 2);
	readonly firstGame = $derived(this.prefs.ready && !this.hero.row && !this.hero.pendingVersion && !library.rows.length ? this.prefs.latest : null);
	readonly pixelLine = $derived.by(() => {
		const { installingId, row, pendingVersion } = this.hero;
		const server = this.#lastServer;
		if (!this.nick) return t('home.pixel.signIn');
		if (installingId) return t('progress.installingMinecraft', { version: splitVersionId(installingId).game });
		if (server && server.lastPlayed >= (row?.lastPlayed ?? 0) * 1000 - 120_000) {
			return t('home.pixel.server', { name: server.server.name, when: formatLastPlayed(Math.floor(server.lastPlayed / 1000)) });
		}
		if (row) {
			return row.lastPlayed
				? t('home.pixel.continue', { name: displayName(row), when: formatLastPlayed(row.lastPlayed) })
				: t('home.pixel.ready', { name: displayName(row) });
		}
		if (pendingVersion) return t('home.pixel.notDownloaded', { version: describeVersion(pendingVersion) });
		if (this.prefs.catalogError) return t('home.pixel.offline');
		return this.firstGame ? t('home.pixel.first') : t('home.pixel.pick');
	});
	readonly primaryLabel = $derived.by(() => {
		if (this.busy) return t('common.cancel');
		if (!this.nick) return t('common.signIn');
		if (this.hero.row) return t('common.play');
		if (this.hero.pendingVersion) return t('common.install');
		return this.firstGame ? t('common.play') : t('instances.new');
	});

	async start() {
		await this.prefs.load();
		await Promise.all([this.prefs.refreshInstalled(), library.refresh()]);
		this.prefs.ready = true;
		void this.prefs.warmCatalog();
		void recentServers.refresh(4);
	}

	choose(rowId: string) {
		this.launcher.updatePrompt = null;
		this.hero.choose(rowId);
	}

	async playRow(row: InstanceListRowDto) {
		const { nick } = this;
		if (!nick) return void navigateApp('/accounts');
		if (this.busy) return;
		await this.launcher.run(() => this.#instances.launchRow(row.rowId, nick), splitVersionId(row.sourceVersionId).game, displayName(row), row.rowId);
	}

	async playRecent(row: InstanceListRowDto) {
		logUi(`Главная: «Играть» у недавней «${displayName(row)}» (${row.rowId})`);
		await this.playRow(row);
	}

	async primaryAction() {
		if (this.busy) return this.#cancel();
		if (!this.nick) return void navigateApp('/accounts');
		const { row, pick } = this.hero;
		if (row) {
			logUi(`Главная: «Играть» на большой карточке → «${displayName(row)}» (${row.rowId}), потому что ${pick.why}`);
			this.hero.keepAsMain(row, 'игрок запустил её с большой карточки');
		}
		const target = this.hero.row;
		const { firstGame } = this;
		if (target || this.hero.pendingVersion || firstGame) playHover.leaps++;
		if (target) await this.playRow(target);
		else if (this.hero.pendingVersion) await this.#install(this.hero.pendingVersion);
		else if (firstGame) {
			await this.#playFirst(firstGame);
		} else createDialog.show();
	}

	playByDoubleClick() {
		const { row } = this.hero;
		if (!this.prefs.ready || this.busy || this.launcher.updatePrompt || !row) return;
		logUi(`Главная: двойной клик по «${displayName(row)}» — запускаю`);
		void this.primaryAction();
	}

	async #cancel() {
		if (this.launcher.busy) return this.launcher.cancel();
		const { installingId } = this.hero;
		await downloads.cancel(downloads.live((j) => j.kind === 'version' && j.title === installingId));
	}

	async #playFirst(game: string) {
		if (this.hero.installing) return;
		this.hero.installing = game;
		const id = await invoke<string>('cosmetics_first_version', { game }).catch(() => game);
		this.hero.installing = null;
		logUi(`Главная: первая игра, ставлю ${id} и сразу запускаю`);
		await this.#install(id, true);
	}

	async #install(id: string, play = false) {
		if (this.hero.installing) return;
		this.prefs.actionError = null;
		this.hero.installing = id;
		const ok = await this.#download(id, play);
		try {
			await this.prefs.refreshInstalled();
			await library.refresh();
		} finally {
			if (ok) this.hero.chosenRowId = id;
			this.hero.installing = null;
		}
		if (!ok) return;
		const row = library.rows.find((r) => r.rowId === id);
		if (row && this.nick && (play || (await wantsPlayAfterInstall()))) await this.playRow(row);
	}

	async #download(id: string, play: boolean): Promise<boolean> {
		try {
			await this.prefs.screen.installVanillaVersion(id);
			return true;
		} catch (e) {
			showInstallFailure(e, () => void this.#install(id, play));
			return false;
		}
	}
}
