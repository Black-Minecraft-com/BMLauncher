const VISIBLE_MS = 7000;
const NOTED_MS = 12000;

export const launchNotice = $state<{ current: { id: number; title: string | null; note: string | null } | null }>({ current: null });

let seq = 0;

export function showLaunchNotice(title?: string | null, note: string | null = null) {
	const id = ++seq;
	launchNotice.current = { id, title: title?.trim() || null, note };
	setTimeout(() => {
		if (launchNotice.current?.id === id) launchNotice.current = null;
	}, note ? NOTED_MS : VISIBLE_MS);
}

export function hideLaunchNotice() {
	launchNotice.current = null;
}
