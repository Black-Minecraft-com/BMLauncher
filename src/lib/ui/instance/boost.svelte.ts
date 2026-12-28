import { t } from '#lib/i18n/index.svelte.ts';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { invalidateContentUpdates } from './contentUpdates.svelte.ts';

export type BoostItem = {
	slot: 'render' | 'logic' | 'memory' | 'loading' | 'hidden' | 'screen' | 'small' | 'background';
	title: string;
	state: 'free' | 'on' | 'off' | 'yours';
	file: string | null;
	neededBy: string[];
};

type BoostView = { items: BoostItem[]; offline: boolean };

export class Boost {
	items = $state<BoostItem[]>([]);
	offline = $state(false);
	loading = $state(true);
	working = $state<string | null>(null);
	skipped = $state<string[]>([]);
	error = $state<string | null>(null);

	readonly missing = $derived(this.items.filter((i) => i.state === 'free'));
	readonly ours = $derived(this.items.filter((i) => i.state === 'on' || i.state === 'off'));

	constructor(
		private readonly rowId: string,
		private readonly changed: () => void
	) {}

	async load() {
		this.loading = true;
		try {
			const view = await invoke<BoostView>('boost_plan', { rowId: this.rowId });
			this.items = view.items;
			this.offline = view.offline;
		} catch (e) {
			this.error = errorText(e);
		}
		this.loading = false;
	}

	installAll() {
		return this.install('all', this.missing);
	}

	flip(item: BoostItem, on: boolean) {
		if (item.state === 'free') return on ? this.install(item.slot, [item]) : undefined;
		return this.run(item.slot, () => invoke('instance_mod_set_enabled', { rowId: this.rowId, file: item.file, enabled: on }));
	}

	removeAll() {
		return this.run('remove', () => invoke('boost_remove', { rowId: this.rowId }));
	}

	private install(what: string, items: BoostItem[]) {
		return this.run(what, async () => {
			this.skipped = await invoke<string[]>('boost_install', { rowId: this.rowId, slots: items.map((i) => i.slot), title: t('boost.title') });
		});
	}

	private async run(what: string, work: () => Promise<unknown>) {
		if (this.working) return;
		this.working = what;
		this.error = null;
		this.skipped = [];
		try {
			await work();
		} catch (e) {
			this.error = errorText(e);
		}
		invalidateContentUpdates(this.rowId);
		this.changed();
		await this.load();
		this.working = null;
	}
}
