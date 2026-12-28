import { t } from '#lib/i18n/index.svelte.ts';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import type { HomePersistDto, JavaInstallationDto } from '#lib/packages/home/index.ts';
import { InstancesFacade } from '#lib/packages/instances/index.ts';
import { PERSIST_EVENT } from '../library.svelte.ts';
import type { SettingsHome } from './settingsHome.svelte.ts';

export class JavaDefault {
	private readonly files = new InstancesFacade();
	private readonly browse = '__browse__';
	private installations = $state.raw<JavaInstallationDto[]>([]);
	scanning = $state(false);
	saving = $state(false);

	constructor(private readonly settings: SettingsHome) {}

	get path() {
		const home = this.settings.home;
		return home?.useCustomJava ? home.customJavaExecutable ?? '' : '';
	}

	get options() {
		const choices = this.installations.map(item => ({ value: item.path, label: item.label, note: item.path }));
		if (this.path && !choices.some(item => item.value === this.path)) {
			choices.push({ value: this.path, label: t('settings.java.custom'), note: this.path });
		}
		return [
			{ value: '', label: t('instance.settings.javaAuto'), note: t('instance.settings.javaAutoNote') },
			...choices,
			{ value: this.browse, label: t('instance.settings.javaOther') }
		];
	}

	pathFor(major: number) {
		return this.settings.home?.javaByMajor?.[major] ?? '';
	}

	optionsFor(major: number) {
		const path = this.pathFor(major);
		const choices = this.installations.filter(item => item.major === major).map(item => ({ value: item.path, label: item.label, note: item.path }));
		if (path && !choices.some(item => item.value === path)) choices.push({ value: path, label: t('settings.java.custom'), note: path });
		return [
			{ value: '', label: t('settings.java.byMajorNone') },
			...choices,
			{ value: this.browse, label: t('instance.settings.javaOther') }
		];
	}

	async scan(refresh = false) {
		if (this.scanning) return;
		this.scanning = true;
		try {
			this.installations = (await this.settings.screen.listSystemJava(refresh)).installations;
		} catch {
			if (refresh) this.settings.error = t('settings.java.scanFailed');
		} finally {
			this.scanning = false;
		}
	}

	choose(value: string) {
		return this.pick(value, this.path, path => ({ useCustomJava: !!path, customJavaExecutable: path || null }));
	}

	chooseFor(major: number, value: string) {
		return this.pick(value, this.pathFor(major), path => {
			const files = { ...$state.snapshot(this.settings.home?.javaByMajor ?? {}) };
			if (path) files[major] = path;
			else delete files[major];
			return { javaByMajor: files };
		}, major);
	}

	private async pick(value: string, now: string, change: (path: string) => Partial<HomePersistDto>, major?: number) {
		if (this.saving || value === now) return;
		this.saving = true;
		try {
			await this.settings.guard(async () => {
				const path = value === this.browse ? await this.files.pickFile(t('settings.java.pick')) : value;
				if (path == null) return;
				if (path) {
					let found: number;
					try {
						found = await invoke<number>('java_check_default', { path });
					} catch (error) {
						throw new Error(t(String(error).startsWith('javaCheck.') ? String(error) : 'settings.java.invalidFile'));
					}
					if (major && found !== major) throw new Error(t('settings.java.wrongMajor', { found, major }));
				}
				if (!this.settings.home) return;
				const next = { ...$state.snapshot(this.settings.home), ...change(path) };
				await this.settings.screen.savePersist(next);
				this.settings.home = next;
				window.dispatchEvent(new Event(PERSIST_EVENT));
			});
		} finally {
			this.saving = false;
		}
	}
}
