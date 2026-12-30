import { t } from '#lib/i18n/index.svelte.ts';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { newPlaces, type ProjectVersionBrief } from '#lib/ui/catalog/installWhere.ts';
import type { Hit } from '#lib/ui/catalog/types.ts';
import { createHomeScreen, type MinecraftVersionBriefDto } from '#lib/packages/home/index.ts';
import { BUILD_NAME_MAX } from '#lib/packages/instances/domain/emoji.ts';
import { errorText, splitVersionId } from '#lib/ui/home/describe.ts';
import { GameVersionOrder } from '#lib/ui/library/libraryOrder.ts';
import { getCachedVersionCatalog, setCachedVersionCatalog } from '#lib/versionCatalogSession.ts';
import { buildInBackground, type BuildPlan } from './buildInBackground.ts';
import { LoaderChoice } from './LoaderChoice.svelte.ts';
import { IconComposer } from './IconComposer.svelte.ts';
import { PackSearch } from './PackSearch.svelte.ts';

export type CreateStep = 'start' | 'custom';

export const VANILLA = 'Vanilla';

const LOADER_ORDER = [VANILLA, 'Fabric', 'NeoForge', 'Forge', 'Quilt'] as const;

export type CreateHost = {
	installedIds: () => ReadonlySet<string>;
	refresh: () => Promise<void>;
	created?: (rowId: string, quick: boolean) => void;
};

export class CreateInstanceFlow {
	step = $state<CreateStep>('start');
	loader = $state<string>(VANILLA);
	game = $state<string | null>(null);
	name = $state('');
	versions = $state<MinecraftVersionBriefDto[]>([]);
	loading = $state(false);
	creating = $state(false);
	error = $state<string | null>(null);
	editingIcon = $state(false);

	readonly icon = new IconComposer();
	readonly search = new PackSearch('modpack');
	readonly modSearch = new PackSearch('mod');
	readonly build = new LoaderChoice();

	private readonly screen = createHomeScreen();
	private readonly host: CreateHost;

	constructor(host: CreateHost) {
		this.host = host;
	}

	get loaders(): string[] {
		const present = new Set(this.versions.map((v) => this.loaderOf(v.id)));
		return LOADER_ORDER.filter((l) => l === VANILLA || present.has(l));
	}

	get games(): string[] {
		const list = this.versions
			.filter((v) => this.loaderOf(v.id) === this.loader && this.isRelease(v))
			.map((v) => splitVersionId(v.id).game);
		return [...new Set(list)].sort((a, b) => GameVersionOrder.compare(b, a));
	}

	get versionId(): string | null {
		if (!this.game) return null;
		return this.loader === VANILLA ? this.game : `${this.game}-${this.loader.toLowerCase()}`;
	}

	get autoName(): string {
		return this.game ? `${this.loader === VANILLA ? 'Minecraft' : this.loader} ${this.game}` : '';
	}

	get finalName(): string {
		return (this.name.trim() || this.autoName).slice(0, BUILD_NAME_MAX);
	}

	get canCreate(): boolean {
		return !!this.versionId && !this.creating && !this.loading;
	}

	async start() {
		this.reset();
		await Promise.all([this.loadVersions(), this.icon.load()]);
	}

	toCustom() {
		this.error = null;
		this.step = 'custom';
	}

	toStart() {
		this.error = null;
		this.step = 'start';
	}

	pickLoader(next: string) {
		this.loader = next;
		const games = this.games;
		if (!this.game || !games.includes(this.game)) this.game = games[0] ?? null;
		this.syncBuild();
	}

	pickGame(next: string) {
		this.game = next;
		this.syncBuild();
	}

	dispose() {
		this.search.dispose();
		this.modSearch.dispose();
		this.build.clear();
	}

	async create(): Promise<boolean> {
		const id = this.versionId;
		if (!id || !this.canCreate) return false;
		this.creating = true;
		this.error = null;
		await this.launch(id, this.finalName, null, this.loader === VANILLA ? null : this.build.version);
		return true;
	}

	async createFromMod(hit: Hit): Promise<boolean> {
		if (this.creating) return false;
		this.creating = true;
		this.error = null;
		try {
			const versions = await invoke<ProjectVersionBrief[]>('content_project_versions', { projectId: hit.projectId });
			const cached = getCachedVersionCatalog();
			const catalog = cached && cached.versions.length > 0 ? cached : await this.screen.loadVersionCatalog(false);
			setCachedVersionCatalog(catalog);
			const place = versions.map((v) => newPlaces([v], catalog.versions, 'mod')[0]).find(Boolean);
			if (!place) {
				this.error = t('create.mod.noPlace');
				this.creating = false;
				return false;
			}
			await this.launch(place.versionId, hit.title.slice(0, BUILD_NAME_MAX), { projectId: hit.projectId, title: hit.title }, null);
			return true;
		} catch (e) {
			this.error = errorText(e);
			this.creating = false;
			return false;
		}
	}

	private async launch(versionId: string, name: string, mod: BuildPlan['mod'], loaderBuild: string | null) {
		const icon = await this.icon.render().catch(() => null);
		this.icon.remember();
		void buildInBackground({ versionId, name, loaderBuild, icon, mod }, this.host);
	}

	private reset() {
		this.step = 'start';
		this.error = null;
		this.name = '';
		this.loader = VANILLA;
		this.game = null;
		this.icon.randomize();
	}

	async loadVersions() {
		this.loading = true;
		this.error = null;
		try {
			const cached = getCachedVersionCatalog();
			const cat = cached && cached.versions.length > 0 ? cached : await this.screen.loadVersionCatalog(false);
			setCachedVersionCatalog(cat);
			this.versions = cat.versions;
			this.pickLoader(this.loader);
		} catch (e) {
			this.error = errorText(e);
		} finally {
			this.loading = false;
		}
	}

	private syncBuild() {
		if (this.loader === VANILLA) this.build.clear();
		else void this.build.load(this.loader, this.game);
	}

	private loaderOf(id: string): string {
		return splitVersionId(id).loader ?? VANILLA;
	}

	private isRelease(v: MinecraftVersionBriefDto): boolean {
		return v.versionType === 'release' || v.versionType.startsWith('release-');
	}
}
