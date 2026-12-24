import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';

export type VersionOption = {
	id: string;
	number: string;
	name: string;
	published: string;
	channel: string;
	compatible: boolean;
	current: boolean;
	changelogHtml: string;
};

export type VersionList = {
	title: string;
	gameVersion: string;
	loader: string | null;
	items: VersionOption[];
};

export class VersionSwitcher {
	list = $state<VersionList | null>(null);
	loading = $state(true);
	switching = $state(false);
	error = $state<string | null>(null);
	query = $state('');
	showIncompatible = $state(false);
	pickedId = $state<string | null>(null);

	private readonly rowId: string;
	private readonly path: string;

	constructor(rowId: string, path: string) {
		this.rowId = rowId;
		this.path = path;
	}

	get visible(): VersionOption[] {
		const q = this.query.trim().toLowerCase();
		return (this.list?.items ?? []).filter(
			(v) =>
				(this.showIncompatible || v.compatible || v.current) &&
				(!q || v.number.toLowerCase().includes(q) || v.name.toLowerCase().includes(q))
		);
	}

	get picked(): VersionOption | null {
		return this.list?.items.find((v) => v.id === this.pickedId) ?? null;
	}

	get canSwitch(): boolean {
		const p = this.picked;
		return !!p && !p.current && !this.switching;
	}

	async load() {
		this.loading = true;
		this.error = null;
		try {
			this.list = await invoke<VersionList>('content_version_list', { rowId: this.rowId, path: this.path });
			this.pickedId = this.list.items.find((v) => v.current)?.id ?? this.visible[0]?.id ?? null;
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.loading = false;
		}
	}

	async apply(): Promise<boolean> {
		const p = this.picked;
		if (!p || !this.canSwitch) return false;
		this.switching = true;
		this.error = null;
		try {
			await invoke('content_version_switch', { rowId: this.rowId, path: this.path, versionId: p.id });
			return true;
		} catch (e) {
			this.error = errorText(e);
			return false;
		} finally {
			this.switching = false;
		}
	}
}
