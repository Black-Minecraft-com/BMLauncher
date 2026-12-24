import { t } from '#lib/i18n/index.svelte.ts';
import { errorText } from '#lib/ui/home/describe.ts';
import { library } from '#lib/ui/library.svelte.ts';
import { DEFAULT_SKINS, checkSkin, defaultChoice, readFile, sameSkin, savedChoice, skinsApi, type Profile, type SavedSkin, type SkinChoice, type SkinsState } from '../api.ts';
import { currentSkin } from '../current.svelte.ts';
import { keptInPlace } from '../skinName.ts';

export class SkinShelf {
	store = $state<SkinsState>({ saved: [], localSelected: null });
	loading = $state(true);
	error = $state<string | null>(null);
	profileError = $state<string | null>(null);
	#loaded = $state.raw<{ uuid: string; profile: Profile } | null>(null);
	readonly account = $derived(library.account);
	readonly msUuid = $derived(this.account?.kind === 'microsoft' ? (this.account.uuid ?? null) : null);
	readonly profile = $derived(this.#loaded && this.#loaded.uuid === this.msUuid ? this.#loaded.profile : null);
	readonly displayName = $derived(this.profile?.name ?? this.account?.name ?? t('skins.default.claw'));
	readonly currentKey = $derived(this.msUuid ? (this.profile?.skinKey ?? null) : null);
	readonly activeCape = $derived(this.profile?.capes.find((c) => c.active) ?? null);
	readonly current = $derived.by((): SkinChoice => {
		const { profile } = this;
		if (!this.msUuid || !profile?.skinDataUrl) return { key: 'remote', name: this.displayName, variant: currentSkin.variant, url: currentSkin.url };
		const match = this.#choices.find((c) => sameSkin(profile.skinKey, c.key));
		return {
			key: profile.skinKey ?? 'remote',
			name: match?.name ?? profile.name,
			variant: profile.skinVariant,
			url: profile.skinDataUrl,
			savedId: match?.savedId
		};
	});
	#choices = $derived([...this.store.saved.map(savedChoice), ...DEFAULT_SKINS.map((s) => defaultChoice(s))]);

	accept(uuid: string, profile: Profile) {
		this.#loaded = { uuid, profile };
	}

	keep(saved: SavedSkin) {
		this.store = { ...this.store, saved: keptInPlace(this.store.saved, saved) };
	}

	async load() {
		const uuid = this.msUuid;
		const stale = () => uuid !== this.msUuid;
		this.loading = true;
		this.error = null;
		try {
			this.store = await skinsApi.state();
			if (stale()) return;
			this.profileError = null;
			this.#loaded = null;
			if (uuid) await this.#loadProfile(uuid, stale);
		} catch (e) {
			if (!stale()) this.error = errorText(e);
		} finally {
			if (!stale()) this.loading = false;
		}
	}

	async add(files: FileList | File[] | null): Promise<SkinChoice | null> {
		const list = files ? Array.from(files) : [];
		const file = list.find((f) => f.type === 'image/png' || f.name.toLowerCase().endsWith('.png'));
		if (!file) {
			if (list.length) this.error = t('skins.badFile');
			return null;
		}
		this.error = null;
		try {
			const url = await readFile(file);
			const check = await checkSkin(url);
			if (!check.ok) {
				this.error = t('skins.badSize', { w: check.width, h: check.height });
				return null;
			}
			const name = file.name.replace(/\.png$/i, '').slice(0, 32) || 'Skin';
			const saved = await skinsApi.add(url.slice(url.indexOf(',') + 1), name, check.variant);
			this.store = { ...this.store, saved: [...this.store.saved, saved] };
			return savedChoice(saved);
		} catch (e) {
			this.error = errorText(e);
			return null;
		}
	}

	async rename(skin: SavedSkin, name: string): Promise<SavedSkin | null> {
		this.error = null;
		try {
			const saved = await skinsApi.update(skin.id, skin.variant, name, null);
			this.keep(saved);
			return saved;
		} catch (e) {
			this.error = errorText(e);
			return null;
		}
	}

	async remove(id: string) {
		try {
			await skinsApi.remove(id);
			this.store = { ...this.store, saved: this.store.saved.filter((s) => s.id !== id) };
		} catch (e) {
			this.error = errorText(e);
		}
	}

	async #loadProfile(uuid: string, stale: () => boolean) {
		try {
			const profile = await skinsApi.profile(uuid);
			if (!stale()) this.accept(uuid, profile);
		} catch (e) {
			if (!stale()) this.profileError = errorText(e);
		}
	}
}
