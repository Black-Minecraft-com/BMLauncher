import { t } from '#lib/i18n/index.svelte.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import type { InstanceListRowDto } from '#lib/packages/instances/index.ts';
import { openFolder } from '../folders.ts';
import { displayName, errorText } from '../home/describe.ts';
import { playFromList, quickLauncher } from '../quickPlay.svelte.ts';
import { downloads } from './downloads.svelte.ts';
import type { Job, JobKind } from './types.ts';

const PLAYABLE: readonly JobKind[] = ['version', 'modpack'];
const OPENABLE: readonly JobKind[] = ['mod', 'resourcepack', 'shader', 'datapack', 'update', 'backup'];

const HOMES: Partial<Record<JobKind, string>> = { mod: 'mods', resourcepack: 'resourcepacks', shader: 'shaderpacks' };

export type FinishedAction = { text: string; main: boolean; go: () => void };

export function finishedAction(job: Job): FinishedAction | null {
	if (job.kind === 'import') return { text: t('common.open'), main: false, go: () => void navigateApp('/instances') };
	const row = downloads.rowOf(job);
	if (!row) return null;
	if (PLAYABLE.includes(job.kind)) {
		if (quickLauncher.busy) return null;
		return {
			text: t('common.play'),
			main: true,
			go: () => {
				downloads.show(false);
				void playFromList(row);
			}
		};
	}
	if (!OPENABLE.includes(job.kind)) return null;
	return { text: t('common.open'), main: false, go: () => openThing(row, job) };
}

const TABS: Partial<Record<JobKind, string>> = { mod: 'mods', resourcepack: 'resourcepacks', shader: 'shaders', datapack: 'datapacks', update: 'updates', backup: 'backups' };

let clicks = 0;

export function openThing(row: InstanceListRowDto, job: Job) {
	const query = new URLSearchParams({ row: row.rowId, label: displayName(row), at: String(++clicks) });
	const tab = TABS[job.kind];
	if (tab) query.set('tab', tab);
	if (job.file) {
		query.set('file', job.file);
		query.set('name', job.title ?? '');
	}
	void navigateApp(`/instances/browse?${query}`);
}

export function openRow(row: InstanceListRowDto) {
	const query = new URLSearchParams({ row: row.rowId, label: displayName(row) });
	void navigateApp(`/instances/browse?${query}`);
}

export function openPlace(row: InstanceListRowDto, job: Job) {
	void openFolder.instance(row.rowId, job.file ?? HOMES[job.kind] ?? null).catch((e) => downloads.note(errorText(e), true));
}
