import { errorText, isCancelled } from '../home/describe.ts';
import { trouble } from './trouble.svelte.ts';

export function showInstallFailure(e: unknown, retry: (() => void) | null = null): void {
	if (!isCancelled(e)) trouble.installFailed(errorText(e), retry);
}
