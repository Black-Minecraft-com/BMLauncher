import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { logUi } from '#lib/ui/uiLog.ts';

class Changelogs {
	private html = $state<Record<string, string>>({});
	private pending = $state<Record<string, boolean>>({});
	private asked = new Set<string>();

	of(id: string): string | undefined {
		return this.html[id];
	}

	loading(id: string): boolean {
		return !!this.pending[id];
	}

	want(ids: readonly string[]) {
		const fresh = ids.filter((id) => !this.asked.has(id));
		if (fresh.length === 0 || !isTauriAvailable()) return;
		for (const id of fresh) {
			this.asked.add(id);
			this.pending[id] = true;
		}
		void invoke<Record<string, string>>('content_version_changelogs', { ids: fresh })
			.then((got) => Object.assign(this.html, got))
			.catch((e) => {
				for (const id of fresh) this.asked.delete(id);
				logUi(`Списки изменений версий не загрузились: ${String(e)}`);
			})
			.finally(() => {
				for (const id of fresh) delete this.pending[id];
			});
	}
}

export const changelogs = new Changelogs();
