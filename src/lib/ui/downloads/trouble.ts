import type { Job } from './types.ts';

export type Busy = 'work' | 'paused' | 'offline';

export function secondsLeft(nextAt: number, now: number): number {
	return Math.max(0, Math.ceil((nextAt - now) / 1000));
}

export function troubleKey(kind: 'offline' | 'network' | 'server', left: number): string {
	return left > 0 ? `crate.net.${kind}` : 'crate.net.now';
}

export function busyWith(running: readonly Pick<Job, 'paused' | 'trouble'>[]): Busy | null {
	if (!running.length) return null;
	const going = running.filter((j) => !j.paused);
	if (!going.length) return 'paused';
	return going.every((j) => j.trouble?.kind === 'offline') ? 'offline' : 'work';
}
