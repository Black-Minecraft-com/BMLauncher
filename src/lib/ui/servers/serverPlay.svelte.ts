import { t } from '#lib/i18n/index.svelte.ts';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { createHomeScreen, type LaunchVanillaOutcomeDto } from '#lib/packages/home/index.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { library } from '../library.svelte';
import { GameLauncher } from '../launch.svelte';
import { errorText, isCancelled, splitVersionId } from '../home/describe';
import { showInstallFailure } from '../trouble/installFailure';
import { recentServers } from './recentServers.svelte';
import type { ServerHit } from './types';

const screen = createHomeScreen();

export const serverLauncher = new GameLauncher(() => library.refresh());

export const serverPlay = $state<{ id: string | null }>({ id: null });

const serverChoice = $state({ changed: 0 });

function choiceKey(projectId: string): string {
	return `server-version:${projectId}`;
}

function compareVersions(a: string, b: string): number {
	const pa = a.split(/[.-]/).map((x) => Number.parseInt(x, 10));
	const pb = b.split(/[.-]/).map((x) => Number.parseInt(x, 10));
	for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
		const x = Number.isNaN(pa[i]) ? -1 : (pa[i] ?? 0);
		const y = Number.isNaN(pb[i]) ? -1 : (pb[i] ?? 0);
		if (x !== y) return x - y;
	}
	return 0;
}

export function serverVersion(s: ServerHit): string | null {
	if (s.recommendedVersion) return s.recommendedVersion;
	const plain = s.gameVersions.filter((v) => /^\d+\.\d+(\.\d+)?$/.test(v));
	return [...(plain.length ? plain : s.gameVersions)].sort(compareVersions).pop() ?? null;
}

function packKey(versionId: string): string {
	return `server-pack:${versionId}`;
}

function rememberedPackRow(versionId: string): string | null {
	try {
		const id = localStorage.getItem(packKey(versionId));
		return id && library.rows.some((r) => r.rowId === id) ? id : null;
	} catch {
		return null;
	}
}

async function packRow(s: ServerHit): Promise<string> {
	const versionId = s.packVersionId!;
	const known = rememberedPackRow(versionId);
	if (known) return known;
	const installed = await invoke<{ rowId: string }>('modpack_install', {
		projectId: s.packProjectId,
		title: s.packName ?? s.name,
		versionId
	});
	try {
		localStorage.setItem(packKey(versionId), installed.rowId);
	} catch {
		void 0;
	}
	await library.refresh();
	return installed.rowId;
}

function installedVanilla(version: string): string | null {
	return library.rows.find((r) => r.kind === 'primary' && r.sourceVersionId === version && !splitVersionId(r.sourceVersionId).loader)?.rowId ?? null;
}

export function installedServerVersion(s: ServerHit): string | null {
	const recommended = serverVersion(s);
	if (recommended && installedVanilla(recommended)) return recommended;
	const range = new Set(s.gameVersions);
	const have = library.rows
		.filter((r) => r.kind === 'primary' && !splitVersionId(r.sourceVersionId).loader && range.has(r.sourceVersionId))
		.map((r) => r.sourceVersionId)
		.sort(compareVersions);
	return have.pop() ?? null;
}

export function isVersionInstalled(version: string): boolean {
	return !!installedVanilla(version);
}

export function chosenServerVersion(s: ServerHit): string | null {
	void serverChoice.changed;
	try {
		const picked = localStorage.getItem(choiceKey(s.projectId));
		if (picked && s.gameVersions.includes(picked)) return picked;
	} catch {
		void 0;
	}
	return installedServerVersion(s) ?? serverVersion(s);
}

export function pickServerVersion(s: ServerHit, version: string) {
	try {
		localStorage.setItem(choiceKey(s.projectId), version);
	} catch {
		void 0;
	}
	serverChoice.changed++;
}

async function vanillaRow(version: string): Promise<string> {
	const find = () => installedVanilla(version);
	const existing = find();
	if (existing) return existing;
	await screen.installVanillaVersion(version);
	await library.refresh();
	const row = find();
	if (!row) throw new Error(t('servers.play.noInstance'));
	return row;
}

export async function playOnRow(rowId: string, name: string, address: string, version: string) {
	if (serverPlay.id || serverLauncher.busy) return;
	const nick = library.account?.name ?? null;
	if (!nick) return void navigateApp('/accounts');
	serverPlay.id = `row:${address}`;
	try {
		await serverLauncher.run(() => invoke<LaunchVanillaOutcomeDto>('instances_launch_row', { rowId, nick, server: address, serverName: name }), version, name, rowId);
	} catch (e) {
		if (isCancelled(e)) serverLauncher.sayBriefly(t('progress.installCancelled'));
		else serverLauncher.fail(t('progress.launchFailed', { error: errorText(e) }));
	} finally {
		serverPlay.id = null;
	}
}

export async function playServer(s: ServerHit) {
	if (serverPlay.id || serverLauncher.busy) return;
	const nick = library.account?.name ?? null;
	if (!nick) return void navigateApp('/accounts');
	if (!s.address) return;
	serverPlay.id = s.projectId;
	try {
		const modpack = s.contentKind === 'modpack' && !!s.packProjectId && !!s.packVersionId;
		const version = chosenServerVersion(s);
		if (!modpack && !version) throw new Error(t('servers.play.noVersion'));
		const rowId = await (modpack ? packRow(s) : vanillaRow(version!)).catch((e) => showInstallFailure(e));
		if (!rowId) return;
		const row = library.rows.find((r) => r.rowId === rowId);
		recentServers.remember(s);
		await serverLauncher.run(
			() => invoke<LaunchVanillaOutcomeDto>('instances_launch_row', { rowId, nick, server: s.address, serverName: s.name }),
			row ? splitVersionId(row.sourceVersionId).game : (version ?? ''),
			s.name,
			rowId
		);
	} catch (e) {
		if (isCancelled(e)) serverLauncher.sayBriefly(t('progress.installCancelled'));
		else serverLauncher.fail(t('progress.launchFailed', { error: errorText(e) }));
	} finally {
		serverPlay.id = null;
	}
}
