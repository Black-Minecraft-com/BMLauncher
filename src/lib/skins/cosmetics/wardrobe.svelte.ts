import { invoke } from '#lib/packages/core-bridge/index.ts';
import { unpack } from '#lib/workshop/capes/design.ts';
import { isOfficial, officialUrl } from '#lib/workshop/capes/official.ts';
import { optifineNick } from '#lib/workshop/capes/optifine.ts';
import { optifineShelf } from '#lib/workshop/capes/optifineShelf.svelte.ts';
import { capeUrl } from '#lib/workshop/capes/picture.ts';
import type { ActiveAccount } from '#lib/ui/account.ts';
import { accountKey } from '#lib/ui/accountKey.ts';
import { SLOTS, dress, loadCatalog, settle, type Catalog, type Cosmetic, type Outfit, type Slot, type Theme } from './catalog';
import { baseOf, styled, written, type Dye, type Effect } from './dye';

type Prefs = { enabled: boolean; showMine: boolean; showOthers: boolean; wearing: Outfit; cape?: string | null; hideDrawings?: boolean };

class Wardrobe {
	items = $state.raw<Cosmetic[]>([]);
	dyes = $state.raw<Dye[]>([]);
	effects = $state.raw<Effect[]>([]);
	themes = $state.raw<Theme[]>([]);
	enabled = $state(true);
	showMine = $state(true);
	showOthers = $state(true);
	hideDrawings = $state(false);
	cape = $state<string | null>(null);
	wearing = $state.raw<Outfit>({});
	error = $state<string | null>(null);
	swapped = $state.raw<Cosmetic | null>(null);

	readonly visible = $derived<Outfit>(this.enabled && this.showMine ? this.wearing : {});

	readonly drape = $derived.by(() => {
		if (!this.enabled || !this.showMine) return null;
		if (isOfficial(this.cape)) return officialUrl(this.cape);
		const nick = optifineNick(this.cape);
		if (nick) return optifineShelf.url(nick);
		const cape = unpack(this.cape);
		return cape && capeUrl(cape);
	});

	private saving: Promise<void> = Promise.resolve();
	private edits = 0;
	private account: ActiveAccount | null = null;
	private readonly closets = new Map<string, Prefs>();

	private catalog = $state.raw<Catalog | null>(null);

	readonly worn = $derived(SLOTS.flatMap((slot) => this.in(slot) ?? []));

	readonly ticker = $derived(this.catalog?.ticker);

	private find = (id: string) => this.catalog?.get(id);

	in(slot: Slot): Cosmetic | undefined {
		const id = this.wearing[slot];
		return id ? this.find(id) : undefined;
	}

	private get prefs(): Prefs {
		return { enabled: this.enabled, showMine: this.showMine, showOthers: this.showOthers, wearing: this.wearing, cape: this.cape, hideDrawings: this.hideDrawings };
	}

	follow(account: ActiveAccount | null): Promise<void> {
		const key = accountKey(account);
		if (key === accountKey(this.account)) return Promise.resolve();
		this.account = account;
		this.swapped = null;
		this.error = null;
		this.take(this.closets.get(key) ?? { enabled: true, showMine: true, showOthers: true, wearing: {} });
		return this.load();
	}

	private take(prefs: Prefs) {
		const wearing = this.catalog ? settle(prefs.wearing, this.find) : prefs.wearing;
		this.enabled = prefs.enabled;
		this.showMine = prefs.showMine;
		this.showOthers = prefs.showOthers;
		this.hideDrawings = prefs.hideDrawings ?? false;
		this.cape = prefs.cape ?? null;
		void optifineShelf.ask(optifineNick(this.cape));
		if (JSON.stringify(wearing) !== JSON.stringify(this.wearing)) this.wearing = wearing;
	}

	async load(): Promise<void> {
		const { edits, account } = this;
		try {
			await this.saving;
			const [catalog, prefs] = await Promise.all([loadCatalog(), account ? invoke<Prefs>('cosmetics_state', { account }) : null]);
			if (!this.catalog) {
				this.catalog = catalog;
				this.items = catalog.items;
				this.dyes = catalog.dyes;
				this.effects = catalog.effects;
				this.themes = catalog.themes;
			}
			if (prefs && edits === this.edits && account === this.account) {
				this.take(prefs);
				this.closets.set(accountKey(account), this.prefs);
				if (this.catalog && this.worn.some((item) => item.effect)) this.sparkle(undefined);
			}
		} catch (e) {
			if (account === this.account) this.error = String(e);
		}
	}

	private save(): Promise<void> {
		const { account, prefs } = this;
		const key = accountKey(account);
		if (!this.closets.has(key)) return Promise.resolve();
		this.edits++;
		this.closets.set(key, prefs);
		this.saving = this.saving.then(async () => {
			try {
				await invoke<Prefs>('cosmetics_save', { account, prefs });
				if (account === this.account) this.error = null;
			} catch (e) {
				if (account === this.account) this.error = String(e);
			}
		});
		return this.saving;
	}

	wears(item: Cosmetic): boolean {
		return baseOf(this.wearing[item.slot] ?? '') === baseOf(item.id);
	}

	toggle(item: Cosmetic) {
		const before = this.wearing;
		const { [item.slot]: worn, ...rest } = before;
		this.wearing = worn && baseOf(worn) === baseOf(item.id) ? rest : dress(before, item, this.find);
		const gone = SLOTS.find((slot) => slot !== item.slot && before[slot] && !this.wearing[slot]);
		this.swapped = (gone && this.find(before[gone]!)) ?? null;
		if (!this.enabled) this.enabled = true;
		if (!this.showMine) this.showMine = true;
		void this.save();
	}

	wearsKit(items: Cosmetic[]): boolean {
		return items.length > 0 && items.every((item) => this.wears(item));
	}

	toggleKit(items: Cosmetic[]) {
		const on = this.wearsKit(items);
		let next = { ...this.wearing };
		for (const item of items) {
			if (on) delete next[item.slot];
			else next = dress(next, item, this.find);
		}
		this.wearing = next;
		this.swapped = null;
		if (!this.enabled) this.enabled = true;
		if (!this.showMine) this.showMine = true;
		void this.save();
	}

	burns(item: Cosmetic): boolean {
		return !!this.find(baseOf(item.id))?.aura;
	}

	private restyle(slot: Slot | 'all', change: (item: Cosmetic, base: Cosmetic) => Cosmetic) {
		this.swapped = null;
		const next = { ...this.wearing };
		for (const item of this.worn) {
			if (slot !== 'all' && item.slot !== slot) continue;
			const base = this.find(baseOf(item.id));
			if (base) next[item.slot] = change(item, base).id;
		}
		this.wearing = next;
		void this.save();
	}

	paint(dye: Dye | undefined, slot: Slot | 'all' = 'all') {
		this.restyle(slot, (item, base) => this.keep(styled(base, dye, item.effect), item));
	}

	sparkle(effect: Effect | undefined, slot: Slot | 'all' = 'all') {
		this.restyle(slot, (item, base) => this.keep(styled(base, item.dye, effect), item));
	}

	private keep(next: Cosmetic, item: Cosmetic): Cosmetic {
		return this.ticker ? written(next, this.ticker, item.inscription?.text) : next;
	}

	write(item: Cosmetic, text: string) {
		const { ticker } = this;
		if (!ticker || (text && !ticker.allows(text)) || (item.inscription?.text ?? '') === text) return;
		this.restyle(item.slot, (old, base) => written(styled(base, old.dye, old.effect), ticker, text));
	}

	surprise() {
		this.swapped = null;
		const any = <T>(list: T[]) => list[Math.floor(Math.random() * list.length)];
		const style = Math.random() < 0.5 ? any(this.dyes) : undefined;
		let look: Outfit = {};
		for (const slot of SLOTS) {
			const shelf = this.items.filter((item) => item.slot === slot);
			if (!shelf.length || Math.random() > (slot === 'back' ? 0.9 : 0.55)) continue;
			const dye = style ?? (Math.random() < 0.6 ? any(this.dyes) : undefined);
			look = dress(look, styled(any(shelf), dye, undefined), this.find);
		}
		this.wearing = look;
		this.enabled = true;
		this.showMine = true;
		void this.save();
	}

	undress(slot: Slot | 'all' = 'all') {
		this.swapped = null;
		if (slot === 'all') this.wearing = {};
		else {
			const { [slot]: _, ...rest } = this.wearing;
			this.wearing = rest;
		}
		void this.save();
	}

	hang(cape: string | null) {
		this.cape = cape;
		if (cape) this.enabled = this.showMine = true;
		void this.save();
	}

	set(key: 'enabled' | 'showMine' | 'showOthers' | 'hideDrawings', value: boolean) {
		this[key] = value;
		void this.save();
	}
}

export const wardrobe = new Wardrobe();
