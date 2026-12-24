import { t } from '#lib/i18n/index.svelte.ts';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import type { LaunchVanillaOutcomeDto } from '#lib/packages/home/index.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { GameLauncher } from '../launch.svelte';
import { library } from '../library.svelte';
import { OFFLINE_ALLOWED } from '../account';
import { displayName, splitVersionId } from '../home/describe';
import { logUi } from '../uiLog';

export type KidRules = { noNetwork: boolean; onlyWorld: boolean; quiet: boolean; backup: boolean; minutes: number };

type LaunchRequest = { rowId: string; account: string | null; server: string | null; world?: string | null; kid?: KidRules | null };

export const shortcutLauncher = new GameLauncher(() => library.refresh());

async function applyAccount(ref: string | null) {
	if (!ref) return;
	if (ref.startsWith('ms:')) {
		const uuid = ref.slice(3);
		if (!library.accounts.some((a) => a.uuid === uuid)) {
			logUi('Ярлык: учётки из ярлыка больше нет — запускаю с текущей');
			return;
		}
		if (library.home?.selectedAccount !== uuid) await library.chooseAccount({ uuid });
		return;
	}
	if (ref.startsWith('nick:') && OFFLINE_ALLOWED) {
		const nick = ref.slice(5);
		if (nick && (library.home?.selectedAccount || library.home?.selectedNick !== nick)) await library.chooseAccount({ nick });
	}
}

async function runPending() {
	if (!isTauriAvailable() || shortcutLauncher.busy) return;
	let req: LaunchRequest | null = null;
	try {
		req = await invoke<LaunchRequest | null>('shortcut_take_launch');
	} catch {
		return;
	}
	if (!req) return;
	await launchRequest(req);
	if (req.kid?.quiet) await invoke('kid_reveal_if_idle').catch(() => undefined);
}

async function launchRequest(req: LaunchRequest) {
	logUi(`Ярлык: запускаю сборку ${req.rowId}${req.server ? `, сразу на ${req.server}` : ''}${req.world ? `, сразу в мир «${req.world}»` : ''}`);
	await library.refresh();
	const row = library.rows.find((r) => r.rowId === req.rowId);
	if (!row) {
		shortcutLauncher.fail(t('shortcut.missing'));
		return;
	}
	await applyAccount(req.account);
	const nick = library.account?.name;
	if (!nick) {
		shortcutLauncher.fail(t('shortcut.noAccount'));
		void navigateApp('/accounts');
		return;
	}
	const server = req.server?.trim() || null;
	const world = server ? null : req.world?.trim() || null;
	await shortcutLauncher.run(
		() => invoke<LaunchVanillaOutcomeDto>('instances_launch_row', { rowId: row.rowId, nick, server, serverName: server, world, kid: req.kid ?? null }),
		splitVersionId(row.sourceVersionId).game,
		displayName(row),
		req.kid ? undefined : row.rowId
	);
}

let started = false;

export function startShortcutLaunches() {
	if (started || !isTauriAvailable()) return;
	started = true;
	void runPending();
	void import('@tauri-apps/api/event').then(({ listen }) => listen('shortcut-launch', () => void runPending()));
}
