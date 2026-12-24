import { invoke } from '#lib/packages/core-bridge/index.ts';
import type { LaunchVanillaOutcomeDto } from '#lib/packages/home/index.ts';
import { displayName, splitVersionId } from './home/describe';
import { library } from './library.svelte';
import { shortcutLauncher } from './shortcut/shortcutLaunch.svelte';
import { logUi } from './uiLog';

export async function wantsPlayAfterInstall(): Promise<boolean> {
	if (!library.home?.launchAfterInstall) return false;
	return (await invoke<number>('games_running_now').catch(() => 0)) === 0;
}

export async function playAfterInstall(rowId: string): Promise<boolean> {
	await library.refresh();
	if (!(await wantsPlayAfterInstall()) || shortcutLauncher.busy) return false;
	const row = library.rows.find((r) => r.rowId === rowId);
	const nick = library.account?.name;
	if (!row || !nick) return false;
	logUi(`Установка: «${displayName(row)}» готова — запускаю, так велено в настройках`);
	await shortcutLauncher.run(
		() => invoke<LaunchVanillaOutcomeDto>('instances_launch_row', { rowId: row.rowId, nick, server: null, serverName: null, world: null }),
		splitVersionId(row.sourceVersionId).game,
		displayName(row),
		row.rowId
	);
	return true;
}
