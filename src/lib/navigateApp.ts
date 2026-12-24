import { goto } from '$app/navigation';

export function appHref(path: string): string {
	return path.startsWith('/') ? path : `/${path}`;
}
export async function navigateApp(path: string): Promise<void> {
	const href = appHref(path);
	try {
		await goto(href);
	} catch {
		window.location.assign(href);
	}
}
