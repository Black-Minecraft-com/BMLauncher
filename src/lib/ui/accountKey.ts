import type { ActiveAccount } from './account.ts';

export function accountKey(account: ActiveAccount | null): string {
	if (!account) return 'none';
	if (account.kind === 'offline' || !account.uuid) return `off:${account.name}`;
	return `${account.kind === 'ely' ? 'ely' : 'ms'}:${account.uuid}`;
}
