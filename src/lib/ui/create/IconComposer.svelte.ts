import { ICON_BASE, IconManifest, type IconChoice } from './iconManifest.ts';
import { paintIcon } from './iconPaint.ts';
import { RecentIcons } from './recentIcons.ts';


export class IconComposer {
	manifest = $state<IconManifest>(new IconManifest([], []));
	choice = $state<IconChoice | null>(null);
	uploaded = $state<string | null>(null);
	loaded = $state(false);
	failed = $state(false);

	private readonly recents = new RecentIcons(IconComposer.storage());

	private readonly autoPick: boolean;

	constructor(autoPick = true) {
		this.autoPick = autoPick;
	}

	private static storage() {
		try {
			return localStorage;
		} catch {
			return null;
		}
	}

	get recent(): readonly IconChoice[] {
		return this.recentList;
	}

	private recentList = $state<readonly IconChoice[]>(this.recents.list);

	get ready(): boolean {
		return this.loaded && !this.manifest.empty;
	}

	get previewBackground(): string {
		return this.choice ? this.manifest.gradient(this.choice.background) : 'none';
	}

	get previewSymbol(): string {
		return this.choice ? this.manifest.symbolUrl(this.choice.symbol) : '';
	}

	async load() {
		if (this.loaded) return;
		try {
			const res = await fetch(`${ICON_BASE}/manifest.json`);
			if (!res.ok) throw new Error(String(res.status));
			this.manifest = IconManifest.parse(await res.json());
		} catch {
			this.failed = true;
		}
		this.loaded = true;
		if (this.autoPick && !this.choice && !this.uploaded && this.ready) this.randomize();
	}

	randomize() {
		if (this.manifest.empty) return;
		this.uploaded = null;
		this.choice = this.manifest.random();
	}

	setBackground(id: string) {
		this.uploaded = null;
		const symbol = this.choice?.symbol ?? this.manifest.symbols[0]?.id;
		if (symbol) this.choice = { background: id, symbol };
	}

	setSymbol(id: string) {
		this.uploaded = null;
		const background = this.choice?.background ?? this.manifest.backgrounds[0]?.id;
		if (background) this.choice = { background, symbol: id };
	}

	pick(choice: IconChoice) {
		if (!this.manifest.has(choice)) return;
		this.uploaded = null;
		this.choice = { ...choice };
	}

	useUploaded(dataUrl: string) {
		this.uploaded = dataUrl;
	}

	snapshot(): { choice: IconChoice | null; uploaded: string | null } {
		return { choice: this.choice ? { ...this.choice } : null, uploaded: this.uploaded };
	}

	restore(state: { choice: IconChoice | null; uploaded: string | null }) {
		this.choice = state.choice;
		this.uploaded = state.uploaded;
	}

	remember() {
		if (this.uploaded || !this.choice) return;
		this.recents.push(this.choice);
		this.recentList = this.recents.list;
	}

	async render(): Promise<string | null> {
		if (this.uploaded) return this.uploaded.replace(/^data:image\/png;base64,/, '');
		if (!this.choice) return null;
		const url = await paintIcon(this.manifest, this.choice);
		return url && url.replace(/^data:image\/png;base64,/, '');
	}
}
