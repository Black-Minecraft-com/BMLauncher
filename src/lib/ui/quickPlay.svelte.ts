import { get } from 'svelte/store';
import { InstancesFacade, type InstanceListRowDto } from '#lib/packages/instances/index.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import { activeWork, launchingNow } from '#lib/stores/activeWork.ts';
import { GameLauncher } from './launch.svelte';
import { library } from './library.svelte';
import { displayName, splitVersionId } from './home/describe';
import { logUi } from './uiLog';

export const quickLauncher = new GameLauncher(() => library.refresh());

const KEY = 'sidebar-quick-play';

function readHidden(): boolean {
	try {
		return localStorage.getItem(KEY) === 'hidden';
	} catch {
		return false;
	}
}

export const quickButton = $state({ hidden: readHidden() });

export function setQuickButtonHidden(hidden: boolean) {
	quickButton.hidden = hidden;
	try {
		if (hidden) localStorage.setItem(KEY, 'hidden');
		else localStorage.removeItem(KEY);
	} catch {
		void 0;
	}
	logUi(`Кнопка запуска у «Главной» в левом меню: ${hidden ? 'скрыта' : 'показана'}`);
}
const instances = new InstancesFacade();

export function quickRow(): InstanceListRowDto | null {
	const chosen = library.home?.selectedVersionId;
	const kept = chosen ? library.rows.find((r) => r.rowId === chosen) : undefined;
	return kept ?? library.lastPlayed;
}

export async function quickPlay() {
	const row = quickRow();
	if (row) await playFromList(row);
}

export async function playFromList(row: InstanceListRowDto) {
	if (quickLauncher.busy || launchingNow(get(activeWork))) return;
	const nick = library.account?.name;
	if (!nick) return void navigateApp('/accounts');
	logUi(`Быстрый запуск: «${displayName(row)}»`);
	await quickLauncher.run(
		() => instances.launchRow(row.rowId, nick),
		splitVersionId(row.sourceVersionId).game,
		displayName(row),
		row.rowId
	);
}
