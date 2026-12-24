import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import type { HomePersistDto } from '#lib/packages/home/index.ts';

export const NICK_RE = /^[a-zA-Z0-9_]{3,16}$/;

export const OFFLINE_ALLOWED = import.meta.env.VITE_BLAU_NO_OFFLINE !== '1';

export type MicrosoftAccount = { uuid: string; name: string; kind: 'microsoft' | 'ely' };

export type ActiveAccount = { name: string; kind: 'microsoft' | 'ely' | 'offline'; uuid?: string };

export async function listMicrosoftAccounts(): Promise<MicrosoftAccount[]> {
	if (!isTauriAvailable()) return [];
	try {
		return await invoke<MicrosoftAccount[]>('accounts_list');
	} catch {
		return [];
	}
}

export function activeAccount(home: HomePersistDto, accounts: readonly MicrosoftAccount[]): ActiveAccount | null {
	const selected = home.selectedAccount ? accounts.find((a) => a.uuid === home.selectedAccount) : undefined;
	if (selected) return { name: selected.name, kind: selected.kind === 'ely' ? 'ely' : 'microsoft', uuid: selected.uuid };
	if (!OFFLINE_ALLOWED) return null;
	const nick = home.selectedNick?.trim() || home.nicks[0];
	return nick ? { name: nick, kind: 'offline' } : null;
}

const RESERVED_NICKS = new Set(['b0bob0', 'bobobo', 'b0b0b0']);

export function isReservedNick(nick: string): boolean {
	return RESERVED_NICKS.has(nick.trim().toLowerCase());
}

export function isLicensed(account: { kind: string } | null | undefined): boolean {
	return account?.kind === 'microsoft';
}
