import { t } from '#lib/i18n/index.svelte.ts';
import { linkServer, recentServers } from './servers/recentServers.svelte';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { createHomeScreen, type LaunchVanillaOutcomeDto } from '#lib/packages/home/index.ts';
import { InstancesFacade } from '#lib/packages/instances/index.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { getCachedVersionCatalog, setCachedVersionCatalog } from '#lib/versionCatalogSession.ts';
import { downloads } from './downloads/downloads.svelte.ts';
import { errorText, isCancelled, splitVersionId } from './home/describe.ts';
import { invalidateContentUpdates } from './instance/contentUpdates.svelte.ts';
import { library } from './library.svelte';
import { shortcutLauncher } from './shortcut/shortcutLaunch.svelte';
import { logUi } from './uiLog';
import { WORLD_CALL, worldVisit } from './worldcall/worldCall.svelte.ts';
import { addressBook } from './worldcall/AddressBook.svelte.ts';
import { newPlaces, rowFits, type NewPlace, type PlaceRow, type ProjectVersionBrief } from './catalog/installWhere.ts';

export type DeepLinkInstall = {
	projectId: string;
	projectType: 'mod' | 'modpack' | 'resourcepack' | 'shader';
	versionId: string | null;
	title: string | null;
};

export type DeepLinkPlay = {
	server: string;
	version: string;
	title: string | null;
};

type DeepLinkRequest = { install: DeepLinkInstall | null; play: DeepLinkPlay | null; join: { code: string } | null; friend: string | null; error: string | null };

type ShaderHelpDto = { hasPacks: boolean; state: string; name?: string; projectId?: string };

const SHADER_LOADERS = ['fabric', 'quilt', 'neoforge', 'forge'];

export type DeepLinkDialog =
	| { kind: 'where'; install: DeepLinkInstall; title: string; rows: PlaceRow[]; places: NewPlace[] }
	| { kind: 'modpack'; install: DeepLinkInstall; title: string }

export const deepLinkDialog = $state<{ current: DeepLinkDialog | null }>({ current: null });

export function deepLinkClose() {
	deepLinkDialog.current = null;
}

async function loadCatalog() {
	const screen = createHomeScreen();
	const cached = getCachedVersionCatalog();
	const catalog = cached && cached.versions.length > 0 ? cached : await screen.loadVersionCatalog(false);
	setCachedVersionCatalog(catalog);
	return catalog;
}

function placesFor(install: DeepLinkInstall, versions: readonly ProjectVersionBrief[], catalog: readonly { id: string; versionType: string }[]): NewPlace[] {
	if (install.projectType === 'shader') {
		const withLoaders = versions.map((v) => ({ gameVersions: v.gameVersions, loaders: SHADER_LOADERS }));
		return newPlaces(withLoaders, catalog, 'mod');
	}
	return newPlaces(versions, catalog, install.projectType);
}

async function openInstall(install: DeepLinkInstall) {
	const title = install.title ?? install.projectId;
	logUi(`Ссылка: ставлю ${install.projectType} ${install.projectId}, ищу подходящие сборки`);
	try {
		const [versions, catalog, rows] = await Promise.all([
			invoke<ProjectVersionBrief[]>('content_project_versions', { projectId: install.projectId }),
			loadCatalog(),
			new InstancesFacade().loadLibrary().then((lib) => lib.rows)
		]);
		const fitting = rows.filter(
			(r) => rowFits(versions, r, install.projectType) && (install.projectType !== 'shader' || splitVersionId(r.sourceVersionId).loader !== null)
		);
		deepLinkDialog.current = { kind: 'where', install, title, rows: fitting, places: placesFor(install, versions, catalog.versions) };
	} catch (e) {
		logUi(`Ссылка: не вышло найти сборки — ${errorText(e)}`);
		downloads.note(errorText(e), true);
	}
}

async function enableResourcePack(install: DeepLinkInstall, title: string, rowId: string) {
	try {
		await invoke<boolean>('content_enable_resource_pack', { rowId, projectId: install.projectId });
		downloads.note(t('deepLink.resourcepack.done', { title }));
	} catch (e) {
		downloads.note(t('deepLink.resourcepack.enableFailed', { error: errorText(e) }), true);
	}
}

async function helpShader(install: DeepLinkInstall, title: string, rowId: string) {
	const help = await invoke<ShaderHelpDto>('shader_help', { rowId });
	logUi(`Ссылка: шейдер в сборке ${rowId}, Iris/Oculus — ${help.state}`);
	const name = help.name ?? 'Iris';
	if (help.state === 'missing' && help.projectId) {
		await invoke<string[]>('content_install', { rowId, projectId: help.projectId, projectType: 'mod', versionId: null, title: name });
		invalidateContentUpdates(rowId);
		logUi(`Ссылка: поставила ${name} для шейдеров в сборку ${rowId}`);
		downloads.note(t('deepLink.shader.modAdded', { mod: name, title }));
		return;
	}
	if (help.state === 'off') {
		downloads.note(t('deepLink.shader.modOff', { mod: name }));
		return;
	}
	if (help.state === 'noLoader') {
		downloads.note(t('deepLink.shader.noLoader'));
		return;
	}
	if (help.state === 'noMod') {
		downloads.note(t('deepLink.shader.noMod'));
		return;
	}
	downloads.note(t('deepLink.shader.done', { title }));
}

async function installInto(install: DeepLinkInstall, title: string, rowId: string) {
	try {
		logUi(`Ссылка: ставлю ${install.projectType} ${install.projectId} в сборку ${rowId}`);
		await invoke<string[]>('content_install', {
			rowId,
			projectId: install.projectId,
			projectType: install.projectType,
			versionId: install.versionId,
			title
		});
		invalidateContentUpdates(rowId);
		if (install.projectType === 'resourcepack') await enableResourcePack(install, title, rowId);
		if (install.projectType === 'shader') await helpShader(install, title, rowId);
	} catch (e) {
		logUi(`Ссылка: установка не вышла — ${errorText(e)}`);
	}
}

async function runPending() {
	if (!isTauriAvailable()) return;
	let req: DeepLinkRequest | null = null;
	try {
		req = await invoke<DeepLinkRequest | null>('deep_link_take');
	} catch {
		return;
	}
	if (!req) return;
	if (req.error) {
		downloads.note(t('deepLink.badLink', { error: req.error }), true);
		return;
	}
	if (req.play) {
		await runPlay(req.play);
		return;
	}
	if (req.friend) {
		addressBook.follow(req.friend);
		return;
	}
	if (req.join) {
		if (WORLD_CALL) await worldVisit.follow(req.join.code);
		else downloads.note(t('worldCall.soon'), true);
		return;
	}
	const install = req.install;
	if (!install) return;
	if (install.projectType === 'modpack') {
		deepLinkDialog.current = { kind: 'modpack', install, title: install.title ?? install.projectId };
		return;
	}
	await openInstall(install);
}

export async function deepLinkPickRow(rowId: string) {
	const current = deepLinkDialog.current;
	if (current?.kind !== 'where') return;
	deepLinkDialog.current = null;
	await installInto(current.install, current.title, rowId);
}

export async function deepLinkPickNew(versionId: string) {
	const current = deepLinkDialog.current;
	if (current?.kind !== 'where') return;
	deepLinkDialog.current = null;
	try {
		const screen = createHomeScreen();
		await screen.installVanillaVersion(versionId);
		const rows = (await new InstancesFacade().loadLibrary()).rows;
		const row =
			rows.find((r) => r.kind === 'primary' && r.sourceVersionId === versionId) ??
			rows.find((r) => r.sourceVersionId === versionId);
		if (!row) return;
		await installInto(current.install, current.title, row.rowId);
	} catch (e) {
		logUi(`Ссылка: новая сборка не вышла — ${errorText(e)}`);
	}
}

export type PlayCard = {
	play: DeepLinkPlay;
	status: 'working' | 'login' | 'running' | 'error' | 'done';
	step: string;
};

export const playCard = $state<{ current: PlayCard | null }>({ current: null });

function setCard(play: DeepLinkPlay, status: PlayCard['status'], step: string) {
	playCard.current = { play, status, step };
}

function failCard(play: DeepLinkPlay, text: string) {
	logUi(`Ссылка: не вышло зайти на ${play.server} — ${text}`);
	setCard(play, 'error', text);
}

export function deepLinkCardClose() {
	playCard.current = null;
}

export function playCardRetry() {
	const card = playCard.current;
	if (card) void runPlay(card.play);
}

export function playCardCloseAndJoin() {
	const card = playCard.current;
	if (card) void runPlay(card.play, true);
}

export function playCardToLogin() {
	void navigateApp('/accounts');
}

export function resumeLoginPlay() {
	const card = playCard.current;
	if (card?.status !== 'login' || !library.account) return;
	logUi('Ссылка: вошли в аккаунт — продолжаю заход на сервер сам');
	void runPlay(card.play);
}

async function runPlay(play: DeepLinkPlay, closeFirst = false) {
	const title = play.title ?? play.server;
	logUi(`Ссылка: играть на ${play.server}, версия ${play.version}`);
	setCard(play, 'working', t('deepLink.card.searching', { version: play.version }));
	if (shortcutLauncher.busy) return failCard(play, t('deepLink.play.busy'));
	try {
		await library.refresh();
		const nick = library.account?.name ?? null;
		if (!nick) {
			logUi('Ссылка: учётки нет — веду ко входу');
			setCard(play, 'login', t('deepLink.play.noAccount'));
			void navigateApp('/accounts');
			return;
		}
		if (closeFirst) {
			setCard(play, 'working', t('deepLink.card.closing'));
			await invoke<number>('games_close_all');
		} else if ((await invoke<number>('games_running_now')) > 0) {
			logUi('Ссылка: игра уже запущена — спрашиваю, закрыть ли');
			setCard(play, 'running', t('deepLink.card.askClose'));
			return;
		}
		const candidates = library.rows
			.filter((r) => splitVersionId(r.sourceVersionId).game === play.version)
			.sort((a, b) => (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0));
		let rowId: string;
		if (candidates.length === 0) {
			logUi(`Ссылка: сборок на версии ${play.version} нет — создаю ванильную`);
			setCard(play, 'working', t('deepLink.card.downloading', { version: play.version }));
			await createHomeScreen().installVanillaVersion(play.version);
			await library.refresh();
			const row = library.rows.find((r) => r.kind === 'primary' && r.sourceVersionId === play.version);
			if (!row) throw new Error(t('servers.play.noInstance'));
			rowId = row.rowId;
		} else {
			rowId = candidates[0].rowId;
			logUi(`Ссылка: беру сборку ${rowId} — последнюю запущенную из ${candidates.length}`);
		}
		setCard(play, 'working', t('deepLink.card.launching'));
		recentServers.remember(linkServer(play.server, play.version, play.title));
		await launchPlay(rowId, play, title, nick);
		setCard(play, 'done', t('deepLink.card.done'));
	} catch (e) {
		const cancelled = isCancelled(e);
		failCard(play, cancelled ? t('progress.installCancelled') : t('deepLink.card.error', { error: errorText(e) }));
	}
}

async function launchPlay(rowId: string, play: DeepLinkPlay, title: string, nick: string) {
	logUi(`Ссылка: запускаю сборку ${rowId} и сразу захожу на ${play.server}`);
	await shortcutLauncher.run(
		() => invoke<LaunchVanillaOutcomeDto>('instances_launch_row', { rowId, nick, server: play.server, serverName: title }),
		play.version,
		title,
		rowId
	);
}

let started = false;

export function startDeepLinks() {
	if (started || !isTauriAvailable()) return;
	started = true;
	void runPending();
	void import('@tauri-apps/api/event').then(({ listen }) => listen('deep-link-install', () => void runPending()));
}
