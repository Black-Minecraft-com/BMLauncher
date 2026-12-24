import { isTauriAvailable } from '#lib/packages/core-bridge/index.ts';

export async function setFullscreen(on: boolean) {
	if (!isTauriAvailable()) return;
	const { getCurrentWindow } = await import('@tauri-apps/api/window');
	await getCurrentWindow()
		.setFullscreen(on)
		.catch(() => undefined);
}
