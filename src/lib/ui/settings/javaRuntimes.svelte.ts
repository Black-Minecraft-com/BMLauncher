import { t } from '#lib/i18n/index.svelte.ts';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import type { BundledJavaRowDto } from '#lib/packages/home/index.ts';
import type { SettingsHome } from './settingsHome.svelte.ts';
import { JavaDefault } from './JavaDefault.svelte.ts';

type JavaProgress = { phase: string; downloaded?: number; total?: number };
type JavaVendor = { id: string; name: string; majors: number[] };
type JavaUpdateReport = { updated: string[]; fresh: string[]; busy: string[]; failed: string[] };

function bytes(n: number): string {
	if (n < 1024 * 1024) return t('unit.kb', { v: Math.round(n / 1024) });
	return t('unit.mb', { v: (n / (1024 * 1024)).toFixed(1) });
}

export class JavaRuntimes {
	bundled = $state<BundledJavaRowDto[]>([]);
	removing = $state<BundledJavaRowDto | null>(null);
	progress = $state<JavaProgress | null>(null);
	vendors = $state<JavaVendor[]>([]);
	vendor = $state('temurin');
	major = $state(21);
	checking = $state(false);
	report = $state<JavaUpdateReport | null>(null);
	private busyKey = $state<string | null>(null);

	readonly locked = $derived(this.busyKey !== null);
	readonly majors = $derived(this.majorsOf(this.vendor));
	readonly known = $derived([...new Set(this.vendors.flatMap((v) => v.majors))].sort((a, b) => b - a));
	readonly percent = $derived(
		this.progress?.phase === 'download' && this.progress.total && this.progress.downloaded != null
			? Math.min(100, Math.round((this.progress.downloaded / this.progress.total) * 100))
			: null
	);
	readonly progressText = $derived.by(() => {
		const p = this.progress;
		if (!p) return '';
		if (p.phase === 'extract') return t('settings.java.extracting');
		if (p.downloaded == null) return t('settings.java.downloading');
		return p.total
			? t('settings.java.downloadedOf', { done: bytes(p.downloaded), total: bytes(p.total) })
			: t('settings.java.downloaded', { done: bytes(p.downloaded) });
	});

	readonly preferred: JavaDefault;

	constructor(private readonly settings: SettingsHome) {
		this.preferred = new JavaDefault(settings);
	}

	async load() {
		this.vendor = this.settings.home?.javaVendor ?? 'temurin';
		await Promise.all([this.reload(), this.loadVendors()]);
	}

	watch(): () => void {
		if (!isTauriAvailable()) return () => {};
		let stop: (() => void) | undefined;
		let gone = false;
		void import('@tauri-apps/api/event').then(async ({ listen }) => {
			const off = await listen('java-runtimes-changed', () => void this.reload());
			if (gone) off();
			else stop = off;
		});
		return () => {
			gone = true;
			stop?.();
		};
	}

	pickVendor(id: string) {
		this.vendor = id;
		if ((this.settings.home?.javaVendor ?? 'temurin') !== id) void this.settings.save({ javaVendor: id === 'temurin' ? null : id });
		const majors = this.majorsOf(id);
		if (!majors.includes(this.major)) this.major = majors.includes(21) ? 21 : (majors[majors.length - 1] ?? 21);
	}

	has(major: number): boolean {
		return this.bundled.some((b) => b.metaKey === `${this.vendor}-java${major}`);
	}

	async installPicked() {
		const { vendor, major } = this;
		await this.install(`${vendor}-java${major}`, () => invoke('java_install_vendor', { vendor, major }));
	}

	async reinstall(metaKey: string) {
		await this.install(metaKey, () => this.settings.screen.installJavaRuntime(metaKey));
	}

	async remove(metaKey: string) {
		if (this.locked) return;
		this.busyKey = metaKey;
		await this.settings.guard(async () => {
			await this.settings.screen.removeBundledJava(metaKey);
			await this.reload();
		});
		this.busyKey = null;
	}

	async openFolder(metaKey: string) {
		await this.settings.guard(() => this.settings.screen.openBundledJavaFolder(metaKey));
	}

	async checkUpdates() {
		if (this.checking || this.locked) return;
		this.checking = true;
		this.report = null;
		await this.settings.guard(async () => {
			this.report = await invoke<JavaUpdateReport>('java_updates_check_now');
			await this.reload();
		});
		this.checking = false;
	}

	private majorsOf(id: string): number[] {
		return this.vendors.find((v) => v.id === id)?.majors ?? [];
	}

	private async reload() {
		try {
			this.bundled = await this.settings.screen.listBundledJava();
		} catch {
			this.bundled = [];
		}
	}

	private async loadVendors() {
		try {
			this.vendors = await invoke<JavaVendor[]>('java_list_vendors');
			this.pickVendor(this.vendor);
		} catch {
			this.vendors = [];
		}
	}

	private async install(metaKey: string, task: () => Promise<unknown>) {
		if (this.locked || !metaKey) return;
		this.busyKey = metaKey;
		this.progress = { phase: 'download' };
		const stop = await this.followProgress();
		await this.settings.guard(async () => {
			await task();
			await this.reload();
		});
		stop?.();
		this.progress = null;
		this.busyKey = null;
	}

	private async followProgress(): Promise<(() => void) | undefined> {
		if (!isTauriAvailable()) return undefined;
		try {
			const { listen } = await import('@tauri-apps/api/event');
			return await listen<JavaProgress>('java-install-progress', (ev) => (this.progress = ev.payload));
		} catch {
			return undefined;
		}
	}
}
