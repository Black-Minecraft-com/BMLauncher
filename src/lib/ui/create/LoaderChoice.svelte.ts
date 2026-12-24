import { InstancesFacade } from '#lib/packages/instances/index.ts';
import type { LoaderBuildsDto } from '#lib/packages/instances/domain/types.ts';
import { errorText } from '#lib/ui/home/describe.ts';

export type LoaderMode = 'stable' | 'latest' | 'other';

export class LoaderChoice {
	mode = $state<LoaderMode>('stable');
	picked = $state<string | null>(null);
	data = $state<LoaderBuildsDto | null>(null);
	loading = $state(false);
	error = $state<string | null>(null);

	private readonly instances = new InstancesFacade();
	private ticket = 0;

	get version(): string | null {
		if (!this.data) return null;
		if (this.mode === 'stable') return this.data.stable;
		if (this.mode === 'latest') return this.data.latest;
		return this.picked;
	}

	get options(): { value: string; label: string }[] {
		return (this.data?.builds ?? []).map((b) => ({ value: b.version, label: b.version }));
	}

	async load(loader: string, game: string | null) {
		const ticket = ++this.ticket;
		this.data = null;
		this.picked = null;
		this.error = null;
		if (!game) return;
		this.loading = true;
		try {
			const data = await this.instances.loaderBuilds(loader.toLowerCase(), game);
			if (ticket !== this.ticket) return;
			this.data = data;
			this.picked = data.stable ?? data.latest;
		} catch (e) {
			if (ticket === this.ticket) this.error = errorText(e);
		} finally {
			if (ticket === this.ticket) this.loading = false;
		}
	}

	clear() {
		this.ticket += 1;
		this.data = null;
		this.picked = null;
		this.loading = false;
		this.error = null;
	}

	pickMode(next: LoaderMode) {
		this.mode = next;
	}

	pick(version: string) {
		this.picked = version;
	}
}
