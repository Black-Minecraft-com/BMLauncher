import { writable } from 'svelte/store';

export type ActiveWork = { installing: string } | { launching: string };

const running: ActiveWork[] = [];

export const activeWork = writable<ActiveWork | null>(null);

export function launchingNow(work: ActiveWork | null): boolean {
	return !!work && 'launching' in work;
}

export async function whileActive<T>(work: ActiveWork, task: () => Promise<T>): Promise<T> {
	running.push(work);
	activeWork.set(work);
	try {
		return await task();
	} finally {
		running.splice(running.indexOf(work), 1);
		activeWork.set(running.at(-1) ?? null);
	}
}
