import { invoke } from '#lib/packages/core-bridge/index.ts';
import { playAfterInstall } from './afterInstall.ts';
import { arrivals } from './arriving/arrivals.svelte.ts';
import { downloads } from './downloads/downloads.svelte.ts';
import { library } from './library.svelte.ts';
import { showInstallFailure } from './trouble/installFailure.ts';

export type PackPlan = { projectId: string; title: string; versionId: string; name: string | null };

type Extra = { icon?: string | null; about?: string; installed?: () => void };

export async function packInBackground(plan: PackPlan, extra: Extra = {}): Promise<void> {
	const name = plan.name || plan.title;
	const again = () => void packInBackground(plan, extra);
	if (extra.icon) downloads.expect(plan.title, { name: plan.title, icon: extra.icon });
	arrivals.begin({ projectId: plan.projectId, name, icon: extra.icon ?? null, about: extra.about ?? '', again });
	try {
		const done = await invoke<{ rowId: string }>('modpack_install', plan);
		await library.refresh();
		arrivals.mark(name, 'here', done.rowId);
		extra.installed?.();
		void playAfterInstall(done.rowId);
	} catch (e) {
		arrivals.mark(name, 'stopped');
		showInstallFailure(e, again);
	}
}
