import { invoke } from '#lib/packages/core-bridge/index.ts';

export const INSTANCE_CONTENT_CHANGED = 'instance-content-changed';

export function watchInstanceContent(rowId: string | null): void {
	void invoke('instance_watch', { rowId }).catch(() => {});
}

export function onInstanceContentChanged(rowId: string, callback: () => void): () => void {
	let gone = false;
	let off: (() => void) | undefined;
	void import('@tauri-apps/api/event')
		.then(({ listen }) =>
			listen<{ rowId: string }>(INSTANCE_CONTENT_CHANGED, (e) => {
				if (e.payload.rowId === rowId) callback();
			})
		)
		.then((stop) => {
			if (gone) stop();
			else off = stop;
		})
		.catch(() => {});
	return () => {
		gone = true;
		off?.();
	};
}
