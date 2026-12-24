import { invoke } from '#lib/packages/core-bridge/index.ts';
import { playAfterInstall } from './afterInstall.ts';
import { downloads } from './downloads/downloads.svelte.ts';
import { showInstallFailure } from './trouble/installFailure.ts';

export type PackPlan = { projectId: string; title: string; versionId: string; name: string | null };

type Extra = { icon?: string | null; installed?: () => void };

export async function packInBackground(plan: PackPlan, extra: Extra = {}): Promise<void> {
	if (extra.icon) downloads.expect(plan.title, { name: plan.title, icon: extra.icon });
	downloads.show(true);
	try {
		const done = await invoke<{ rowId: string }>('modpack_install', plan);
		extra.installed?.();
		void playAfterInstall(done.rowId);
	} catch (e) {
		showInstallFailure(e, () => void packInBackground(plan, extra));
	}
}
