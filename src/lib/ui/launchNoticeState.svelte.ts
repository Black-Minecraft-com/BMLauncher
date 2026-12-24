const VISIBLE_MS = 7000;

export const launchNotice = $state<{ current: { id: number; title: string | null } | null }>({ current: null });

let seq = 0;

export function showLaunchNotice(title?: string | null) {
	const id = ++seq;
	launchNotice.current = { id, title: title?.trim() || null };
	setTimeout(() => {
		if (launchNotice.current?.id === id) launchNotice.current = null;
	}, VISIBLE_MS);
}

export function hideLaunchNotice() {
	launchNotice.current = null;
}
