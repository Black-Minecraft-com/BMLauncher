import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { t } from '#lib/i18n/index.svelte.ts';

export type Variant = 'classic' | 'slim';

export type SavedSkin = { id: string; name: string; variant: Variant; dataUrl: string };

export type Cape = { id: string; alias: string; dataUrl: string; active: boolean };

export type Profile = {
	name: string;
	skinKey: string | null;
	skinVariant: Variant;
	skinDataUrl: string | null;
	capes: Cape[];
};

export type SkinsState = { saved: SavedSkin[]; localSelected: string | null };

export type EditResult = { url: string; variant: Variant; capeId: string | null; textureChanged: boolean; name: string };

export type DefaultSkin = { id: string; variant: Variant };

export type SkinChoice = { key: string; name: string; variant: Variant; url: string; savedId?: string };

export const DEFAULT_SKINS: readonly DefaultSkin[] = [
	{ id: 'claw', variant: 'classic' },
	{ id: 'scratch', variant: 'slim' },
	{ id: 'steve', variant: 'classic' },
	{ id: 'alex', variant: 'slim' },
	{ id: 'zuri', variant: 'classic' },
	{ id: 'sunny', variant: 'classic' },
	{ id: 'noor', variant: 'slim' },
	{ id: 'makena', variant: 'slim' },
	{ id: 'kai', variant: 'classic' },
	{ id: 'efe', variant: 'slim' },
	{ id: 'ari', variant: 'classic' }
];

export function defaultUrl(id: string, variant: Variant): string {
	return `/skins/${variant === 'slim' ? 'slim' : 'wide'}/${id}.png`;
}

export function greeterUrl(): string {
	return defaultUrl('claw', 'classic');
}

export function defaultKey(id: string, variant: Variant): string {
	return `default:${id}:${variant}`;
}

export function defaultChoice(skin: DefaultSkin, variant: Variant = skin.variant): SkinChoice {
	return { key: defaultKey(skin.id, variant), name: t(`skins.default.${skin.id}`), variant, url: defaultUrl(skin.id, variant) };
}

export function savedChoice(skin: SavedSkin): SkinChoice {
	return { key: `saved:${skin.id}`, name: skin.name, variant: skin.variant, url: skin.dataUrl, savedId: skin.id };
}

export function sameSkin(a: string | null | undefined, b: string): boolean {
	if (!a) return false;
	if (a === b) return true;
	const [ka, ia] = a.split(':');
	const [kb, ib] = b.split(':');
	return ka === 'default' && kb === 'default' && ia === ib;
}

export async function toBase64(url: string): Promise<string> {
	if (url.startsWith('data:')) return url.slice(url.indexOf(',') + 1);
	const buf = new Uint8Array(await (await fetch(url)).arrayBuffer());
	let bin = '';
	for (let i = 0; i < buf.length; i += 0x8000) bin += String.fromCharCode(...buf.subarray(i, i + 0x8000));
	return btoa(bin);
}

export function readFile(file: File): Promise<string> {
	return new Promise((resolve, reject) => {
		const r = new FileReader();
		r.onload = () => resolve(String(r.result));
		r.onerror = () => reject(r.error);
		r.readAsDataURL(file);
	});
}

function loadImage(url: string): Promise<HTMLImageElement> {
	return new Promise((resolve, reject) => {
		const img = new Image();
		img.onload = () => resolve(img);
		img.onerror = () => reject(new Error('image'));
		if (url.startsWith('https://textures.minecraft.net/')) img.crossOrigin = 'anonymous';
		img.src = url;
	});
}

export async function checkSkin(url: string): Promise<{ ok: boolean; variant: Variant; width: number; height: number }> {
	const img = await loadImage(url);
	const ok = img.width === 64 && (img.height === 64 || img.height === 32);
	if (!ok || img.height === 32) return { ok, variant: 'classic', width: img.width, height: img.height };
	const c = document.createElement('canvas');
	c.width = 64;
	c.height = 64;
	const ctx = c.getContext('2d');
	if (!ctx) return { ok, variant: 'classic', width: 64, height: 64 };
	ctx.drawImage(img, 0, 0);
	const a = ctx.getImageData(54, 20, 2, 12).data;
	let empty = true;
	for (let i = 3; i < a.length; i += 4) if (a[i] !== 0) empty = false;
	return { ok, variant: empty ? 'slim' : 'classic', width: 64, height: 64 };
}

const capeCache = new Map<string, Promise<string>>();

export function capeFront(url: string): Promise<string> {
	let hit = capeCache.get(url);
	if (!hit) {
		hit = loadImage(url).then((img) => {
			const scale = img.width / 64;
			const c = document.createElement('canvas');
			c.width = 10 * 8;
			c.height = 16 * 8;
			const ctx = c.getContext('2d');
			if (!ctx) return url;
			ctx.imageSmoothingEnabled = false;
			ctx.drawImage(img, 1 * scale, 1 * scale, 10 * scale, 16 * scale, 0, 0, c.width, c.height);
			return c.toDataURL();
		});
		capeCache.set(url, hit);
	}
	return hit;
}

export const skinsApi = {
	available: isTauriAvailable,
	state: () => invoke<SkinsState>('skins_state'),
	add: (pngBase64: string, name: string, variant: Variant) => invoke<SavedSkin>('skins_add', { pngBase64, name, variant }),
	update: (id: string, variant: Variant, name: string | null, pngBase64: string | null) =>
		invoke<SavedSkin>('skins_update', { id, variant, name, pngBase64 }),
	toFile: (pngBase64: string, name: string) => invoke<string>('skins_to_file', { pngBase64, name }),
	remove: (id: string) => invoke<void>('skins_remove', { id }),
	selectLocal: (key: string | null) => invoke<void>('skins_select_local', { key }),
	profile: (uuid: string, fresh = false) => invoke<Profile>('skins_profile', { uuid, fresh }),
	ely: (name: string) => invoke<Profile>('skins_ely', { name }),
	face: (uuid: string) => invoke<string | null>('skins_face', { uuid }),
	apply: (uuid: string, key: string, pngBase64: string | null, variant: Variant, capeId: string | null, changeCape: boolean) =>
		invoke<Profile>('skins_apply', { uuid, key, pngBase64, variant, capeId, changeCape })
};
