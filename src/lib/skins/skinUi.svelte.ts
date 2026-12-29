import { ELY_SKINS } from '#lib/workshop/capes/api.ts';
import { SLOTS, type Slot } from './cosmetics/catalog';
import { tabsOf, tabFor, type AccountKind, type SkinTab } from './skinTabs.ts';

export type StageView = { spin: number; tilt: number; zoom: number; focus: number };

const KEY = 'skins-ui';
const PSEUDO_SEEN = 'pseudo-seen';

function pseudoSeenBefore(): boolean {
	try {
		return localStorage.getItem(PSEUDO_SEEN) === '1';
	} catch {
		return true;
	}
}

type Saved = { tab: SkinTab; slot: Slot | 'all' };

function read(): Saved {
	const fallback: Saved = { tab: 'cosmetics', slot: 'all' };
	try {
		const raw = JSON.parse(localStorage.getItem(KEY) ?? 'null');
		if (!raw || typeof raw !== 'object') return fallback;
		return {
			tab: raw.tab === 'skins' || raw.tab === 'pseudo' || raw.tab === 'capes' ? raw.tab : 'cosmetics',
			slot: (SLOTS as readonly string[]).includes(raw.slot) ? raw.slot : 'all'
		};
	} catch {
		return fallback;
	}
}

class SkinUi {
	private saved = read();

	#chosen = $state<SkinTab>(this.saved.tab);
	kind = $state<AccountKind>(undefined);
	readonly tabs = $derived(tabsOf(this.kind, ELY_SKINS));
	readonly tab = $derived(this.kind === undefined ? this.#chosen : tabFor(this.#chosen, this.tabs));
	slot = $state<Slot | 'all'>(this.saved.slot);
	dock = $state<Slot | 'all'>('all');
	pseudoSeen = $state(this.saved.tab === 'pseudo' || pseudoSeenBefore());
	query = $state('');
	onlyNew = $state(false);
	theme = $state<string | null>(null);
	stuck = $state(false);
	wish = $state<'party' | 'fly' | null>(null);
	showSaved = $state(true);
	showCapes = $state(true);
	showDefaults = $state(true);
	showOthers = $state(true);

	scroll: Record<string, number> = {};
	view: StageView = { spin: 0, tilt: 0, zoom: 1, focus: 0 };

	get shelf(): string {
		return this.tab === 'cosmetics' ? `cosmetics:${this.slot}` : this.tab;
	}

	private persist() {
		try {
			localStorage.setItem(KEY, JSON.stringify({ tab: this.tab, slot: this.slot }));
		} catch {
			return;
		}
	}

	setTab(tab: SkinTab) {
		this.#chosen = tab;
		this.persist();
		if (tab !== 'pseudo' || this.pseudoSeen) return;
		this.pseudoSeen = true;
		try {
			localStorage.setItem(PSEUDO_SEEN, '1');
		} catch {
			return;
		}
	}

	setSlot(slot: Slot | 'all') {
		this.slot = slot;
		this.persist();
	}

	open(slot: Slot | 'all') {
		this.query = '';
		this.onlyNew = false;
		this.theme = null;
		this.setTab('cosmetics');
		this.setSlot(slot);
	}
}

export const skinUi = new SkinUi();
