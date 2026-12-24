import { invoke } from '#lib/packages/core-bridge/index.ts';
import { createHomeScreen } from '#lib/packages/home/index.ts';
import { InstancesFacade } from '#lib/packages/instances/index.ts';
import { downloads } from '#lib/ui/downloads/downloads.svelte.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { showInstallFailure } from '#lib/ui/trouble/installFailure.ts';
import { logUi } from '#lib/ui/uiLog.ts';
import type { CreateHost } from './CreateInstanceFlow.svelte.ts';

export type BuildPlan = {
	versionId: string;
	name: string;
	loaderBuild: string | null;
	icon: string | null;
	mod: { projectId: string; title: string } | null;
};

export async function buildInBackground(plan: BuildPlan, host: CreateHost): Promise<void> {
	const instances = new InstancesFacade();
	const fresh = !host.installedIds().has(plan.versionId);
	logUi(`Новая сборка «${plan.name}» на ${plan.versionId}: ${fresh ? 'скачиваю версию' : 'версия уже скачана, делаю сборку из неё'}`);
	if (fresh) downloads.expect(plan.versionId, { name: plan.name, icon: plan.icon && `data:image/png;base64,${plan.icon}` });
	if (fresh || plan.mod) downloads.show(true);
	let made: string | null = null;
	try {
		if (fresh) await createHomeScreen().installVanillaVersion(plan.versionId);
		const row = await instances.createCopy({ sourceVersionId: plan.versionId, label: plan.name, nick: null });
		made = row.rowId;
		if (fresh) downloads.builtFrom(plan.versionId, row.rowId);
		if (plan.loaderBuild) await instances.loaderPin(row.rowId, plan.loaderBuild);
		if (plan.icon) await instances.setInstanceIcon(row.rowId, plan.icon);
		if (plan.mod) await invoke('content_install', { rowId: row.rowId, projectId: plan.mod.projectId, projectType: 'mod', versionId: null, title: plan.mod.title });
		logUi(`Новая сборка «${plan.name}» готова (${row.rowId})`);
		await host.refresh();
		host.created?.(row.rowId, !fresh);
	} catch (e) {
		logUi(`Новая сборка «${plan.name}» не создалась: ${errorText(e)}`);
		await host.refresh();
		showInstallFailure(e, made ? null : () => void buildInBackground(plan, host));
	}
}
