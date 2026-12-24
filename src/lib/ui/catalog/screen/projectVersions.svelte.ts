import { invoke } from '#lib/packages/core-bridge/index.ts';
import type { ProjectVersionBrief } from '../installWhere.ts';

export class ProjectVersions {
	#known = $state<ReadonlyMap<string, ProjectVersionBrief[]>>(new Map());

	known(projectId: string): ProjectVersionBrief[] | null {
		return this.#known.get(projectId) ?? null;
	}

	async of(projectId: string): Promise<ProjectVersionBrief[]> {
		const known = this.#known.get(projectId);
		if (known) return known;
		const list = await invoke<ProjectVersionBrief[]>('content_project_versions', { projectId });
		this.#known = new Map(this.#known).set(projectId, list);
		return list;
	}
}
