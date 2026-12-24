import { invoke as tauriInvoke } from '@tauri-apps/api/core';

export type InvokeFn = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

function getInvoke(): InvokeFn | null {
	if (typeof window === 'undefined') return null;
	const isTauri = '__TAURI_INTERNALS__' in window || '__TAURI__' in window;
	if (!isTauri) return null;
	return tauriInvoke as InvokeFn;
}

export function isTauriAvailable(): boolean {
	if (typeof window === 'undefined') return false;
	return '__TAURI_INTERNALS__' in window || '__TAURI__' in window;
}

export async function invokeRaw<T>(cmd: string, body: Uint8Array, headers: Record<string, string>): Promise<T> {
	if (!isTauriAvailable()) throw new Error('Tauri API is not available.');
	return tauriInvoke<T>(cmd, body, { headers });
}

export async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
	const fn = getInvoke();
	if (!fn) throw new Error('Tauri API is not available.');
	return fn<T>(cmd, args);
}
