import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import type { ServerDetails, ServerHit } from './types';

export type RecentServer = { server: ServerHit; lastPlayed: number; pinned: boolean };

const STORE_KEY = 'recent-servers';
const LIMIT = 12;
const FRESH_MS = 5 * 60_000;
const LINK = 'link:';

export function sameAddress(a: string, b: string): boolean {
	const norm = (s: string) => s.trim().toLowerCase().replace(/\.$/, '').replace(/:25565$/, '').replace(/\.$/, '');
	return !!a && !!b && norm(a) === norm(b);
}

export function isLinkServer(projectId: string): boolean {
	return projectId.startsWith(LINK);
}

export function linkServer(address: string, version: string, title: string | null): ServerHit {
	return {
		projectId: LINK + address.trim().toLowerCase(),
		slug: '',
		name: title?.trim() || address,
		summary: '',
		iconUrl: null,
		banner: null,
		color: null,
		categories: [],
		address,
		playersOnline: null,
		playersMax: null,
		latencyMs: null,
		region: null,
		languages: [],
		contentKind: 'vanilla',
		recommendedVersion: version,
		gameVersions: [version],
		offlineMode: false,
		plays2w: 0,
		follows: 0,
		packProjectId: null,
		packVersionId: null,
		packName: null,
		packIcon: null
	};
}

function load(): RecentServer[] {
	try {
		const raw = JSON.parse(localStorage.getItem(STORE_KEY) ?? '[]');
		if (!Array.isArray(raw)) return [];
		return raw.filter(
			(x): x is RecentServer => !!x && typeof x === 'object' && !!x.server?.projectId && typeof x.lastPlayed === 'number'
		);
	} catch {
		return [];
	}
}

function sorted(list: RecentServer[]): RecentServer[] {
	return [...list].sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.lastPlayed - a.lastPlayed);
}

class RecentServers {
	list = $state<RecentServer[]>(sorted(load()));
	#refreshedAt = 0;

	#save() {
		try {
			localStorage.setItem(STORE_KEY, JSON.stringify($state.snapshot(this.list)));
		} catch {
			return;
		}
	}

	#set(next: RecentServer[]) {
		const pinned = next.filter((r) => r.pinned);
		const rest = next.filter((r) => !r.pinned).sort((a, b) => b.lastPlayed - a.lastPlayed);
		this.list = sorted([...pinned, ...rest.slice(0, Math.max(0, LIMIT - pinned.length))]);
		this.#save();
	}

	remember(server: ServerHit) {
		const same = (r: RecentServer) => r.server.projectId === server.projectId || sameAddress(r.server.address, server.address);
		const old = this.list.find(same);
		const rest = this.list.filter((r) => !same(r));
		this.#set([{ server: $state.snapshot(server) as ServerHit, lastPlayed: Date.now(), pinned: old?.pinned ?? false }, ...rest]);
	}

	forget(projectId: string) {
		this.#set(this.list.filter((r) => r.server.projectId !== projectId));
	}

	togglePin(projectId: string) {
		this.#set(this.list.map((r) => (r.server.projectId === projectId ? { ...r, pinned: !r.pinned } : r)));
	}

	async refresh(limit: number) {
		if (!isTauriAvailable() || Date.now() - this.#refreshedAt < FRESH_MS) return;
		this.#refreshedAt = Date.now();
		const ids = this.list
			.slice(0, limit)
			.map((r) => r.server.projectId)
			.filter((id) => !isLinkServer(id));
		if (!ids.length) return;
		const fresh = await Promise.all(
			ids.map((projectId) => invoke<ServerDetails>('servers_details', { projectId }).then((d) => d.server).catch(() => null))
		);
		const byId = new Map(fresh.filter((s): s is ServerHit => !!s).map((s) => [s.projectId, s]));
		if (!byId.size) return;
		this.#set(this.list.map((r) => (byId.has(r.server.projectId) ? { ...r, server: byId.get(r.server.projectId)! } : r)));
	}
}

export const recentServers = new RecentServers();
