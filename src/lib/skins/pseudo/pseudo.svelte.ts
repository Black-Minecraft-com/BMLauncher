import { invoke } from '#lib/packages/core-bridge/index.ts';
import { readNames, writeNames } from '../skinName.ts';
import type { ActiveAccount } from '#lib/ui/account.ts';
import { accountKey } from '#lib/ui/accountKey.ts';
import { t } from '#lib/i18n/index.svelte.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { logUi } from '#lib/ui/uiLog.ts';
import { greeterUrl, toBase64, type SavedSkin, type Variant } from '../api.ts';

export type LibrarySkin = { id: string; dataUrl: string; variant: Variant };

export type OwnSkin = { id: string | null; url: string; variant: Variant; name: string };

type Stored = { dataUrl: string | null; variant: Variant; shared?: boolean; shareable?: boolean };

export type Inspected = { ok: true; variant: Variant; width: number; height: number } | { ok: false; variant: Variant; width: number; height: number };

const MAX_SIDE = 4096;

export function fits(width: number, height: number): boolean {
	return width >= 64 && width <= MAX_SIDE && width % 64 === 0 && (height === width || height * 2 === width);
}

function loadImage(url: string): Promise<HTMLImageElement> {
	return new Promise((resolve, reject) => {
		const img = new Image();
		img.onload = () => resolve(img);
		img.onerror = () => reject(new Error('image'));
		img.src = url;
	});
}

export async function inspect(url: string): Promise<Inspected> {
	const img = await loadImage(url);
	const { width, height } = img;
	if (!fits(width, height)) return { ok: false, variant: 'classic', width, height };
	if (height * 2 === width) return { ok: true, variant: 'classic', width, height };
	const canvas = document.createElement('canvas');
	canvas.width = width;
	canvas.height = height;
	const ctx = canvas.getContext('2d', { willReadFrequently: true });
	if (!ctx) return { ok: true, variant: 'classic', width, height };
	ctx.drawImage(img, 0, 0);
	const s = width / 64;
	const px = ctx.getImageData(54 * s, 20 * s, 2 * s, 12 * s).data;
	let empty = true;
	for (let i = 3; i < px.length; i += 4) if (px[i] !== 0) empty = false;
	return { ok: true, variant: empty ? 'slim' : 'classic', width, height };
}

class NickFaces {
	private faces = $state<Record<string, string | null>>({});
	private asked = new Set<string>();

	get(nick: string): string | null {
		if (!this.asked.has(nick)) {
			this.asked.add(nick);
			void invoke<Stored>('pseudo_skin_state', { account: { name: nick, kind: 'offline' } })
				.then((stored) => this.put(nick, stored.dataUrl))
				.catch(() => this.asked.delete(nick));
		}
		return this.faces[nick] ?? null;
	}

	put(nick: string, url: string | null) {
		this.asked.add(nick);
		this.faces[nick] = url;
	}
}

export const nickFaces = new NickFaces();

export async function greetNick(nick: string): Promise<void> {
	try {
		const pngBase64 = await toBase64(greeterUrl());
		const stored = await invoke<Stored>('pseudo_skin_greet', { account: { name: nick, kind: 'offline' }, pngBase64 });
		nickFaces.put(nick, stored.dataUrl);
	} catch (e) {
		logUi(`Скин новичка не надет: ${errorText(e)}`);
	}
}

class Pseudo {
	dataUrl = $state<string | null>(null);
	variant = $state<Variant>('classic');
	shared = $state(false);
	shareable = $state(false);
	library = $state<LibrarySkin[]>([]);
	#names = $state.raw<Record<string, string>>(readNames());
	loading = $state(false);
	busy = $state(false);
	error = $state<string | null>(null);

	private account = $state.raw<ActiveAccount | null>(null);
	private round = 0;

	get worn(): { url: string; variant: Variant } | null {
		return this.offline && this.dataUrl ? { url: this.dataUrl, variant: this.variant } : null;
	}

	get offline(): boolean {
		return this.account?.kind === 'offline';
	}

	async follow(account: ActiveAccount | null): Promise<void> {
		if (accountKey(account) === accountKey(this.account) && !this.error) return;
		this.account = account;
		this.dataUrl = null;
		this.variant = 'classic';
		this.shared = false;
		this.shareable = false;
		this.error = null;
		if (account?.kind !== 'offline') return;
		const round = ++this.round;
		this.loading = true;
		try {
			const stored = await invoke<Stored>('pseudo_skin_state', { account });
			if (round === this.round) this.take(stored);
			await this.refresh();
		} catch (e) {
			if (round === this.round) this.error = errorText(e);
		} finally {
			if (round === this.round) this.loading = false;
		}
	}

	async refresh(): Promise<void> {
		try {
			this.library = await invoke<LibrarySkin[]>('pseudo_skin_library');
		} catch {
			this.library = [];
		}
	}

	own(saved: readonly SavedSkin[]): OwnSkin[] {
		const known = new Set(saved.map((s) => s.dataUrl));
		const kept: OwnSkin[] = this.library.map((l, i) => ({ id: l.id, url: l.dataUrl, variant: l.variant, name: this.#names[l.id] ?? t('pseudo.libraryName', { n: this.library.length - i }) })).filter((l) => !known.has(l.url));
		const { dataUrl: url, variant } = this;
		if (url && !known.has(url) && !this.library.some((l) => l.dataUrl === url)) kept.unshift({ id: null, url, variant, name: t('pseudo.mine') });
		return kept;
	}

	rename(id: string, name: string) {
		this.#names = { ...this.#names, [id]: name };
		writeNames(this.#names);
	}

	forget(id: string): Promise<void> {
		return this.run(async () => {
			this.library = await invoke<LibrarySkin[]>('pseudo_skin_forget', { id });
			const { [id]: _gone, ...rest } = this.#names;
			this.#names = rest;
			writeNames(rest);
		});
	}

	private take(stored: Stored) {
		this.dataUrl = stored.dataUrl;
		this.variant = stored.variant;
		this.shared = !!stored.shared;
		this.shareable = !!stored.shareable;
		if (this.account?.kind === 'offline') nickFaces.put(this.account.name, stored.dataUrl);
	}

	private async run(job: (account: ActiveAccount) => Promise<void>): Promise<void> {
		const { account } = this;
		if (!account || account.kind !== 'offline' || this.busy) return;
		this.busy = true;
		this.error = null;
		try {
			await job(account);
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.busy = false;
		}
	}

	set(url: string, variant: Variant): Promise<void> {
		return this.run(async (account) => {
			const pngBase64 = await toBase64(url);
			this.take(await invoke<Stored>('pseudo_skin_set', { account, pngBase64, variant }));
			await this.refresh();
		});
	}

	setVariant(variant: Variant): Promise<void> {
		return this.run(async (account) => {
			this.take(await invoke<Stored>('pseudo_skin_variant', { account, variant }));
		});
	}

	share(on: boolean): Promise<void> {
		return this.run(async (account) => {
			this.take(await invoke<Stored>('pseudo_skin_share', { account, share: on }));
		});
	}

	clear(): Promise<void> {
		return this.run(async (account) => {
			await invoke<void>('pseudo_skin_clear', { account });
			this.take({ dataUrl: null, variant: 'classic' });
		});
	}
}

export const pseudo = new Pseudo();
