import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '../../home/describe';
import type { Details, Tab, Version } from './types';

const lastTab = new Map<string, Tab>();

export class ProjectPage {
	details = $state<Details | null>(null);
	error = $state<string | null>(null);
	tab = $state<Tab>('description');
	versions = $state<Version[] | null>(null);
	versionsError = $state<string | null>(null);
	#projectId: () => string;

	constructor(projectId: () => string) {
		this.#projectId = projectId;
		this.tab = lastTab.get(projectId()) ?? 'description';
	}

	get #wantsVersions(): boolean {
		return this.tab === 'versions' || this.tab === 'changelog';
	}

	async open() {
		if (this.#wantsVersions) void this.loadVersions();
		this.error = null;
		try {
			this.details = await invoke<Details>('content_project', { projectId: this.#projectId() });
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async loadVersions() {
		if (this.versions) return;
		this.versionsError = null;
		try {
			this.versions = await invoke<Version[]>('content_project_versions', { projectId: this.#projectId() });
		} catch (e) {
			this.versionsError = errorText(e);
		}
	}

	pickTab(next: Tab) {
		this.tab = next;
		lastTab.set(this.#projectId(), next);
		if (this.#wantsVersions) void this.loadVersions();
	}

	versionName(id: string | null): string | null {
		const v = id ? this.versions?.find((x) => x.id === id) : null;
		return v ? v.name || v.versionNumber : null;
	}
}
