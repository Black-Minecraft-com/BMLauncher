import { t } from '#lib/i18n/index.svelte.ts';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import type { JavaInstallationDto } from '#lib/packages/home/index.ts';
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

	async choose(value: string) {
		if (this.saving || value === this.path) return;
		this.saving = true;
		try {
			await this.settings.guard(async () => {
				const path = value === this.browse ? await this.files.pickFile(t('settings.java.pick')) : value;
				if (path == null) return;
				if (path) {
					try {
						await invoke<number>('java_check_default', { path });
					} catch (error) {
						throw new Error(t(String(error).startsWith('javaCheck.') ? String(error) : 'settings.java.invalidFile'));
					}
				}
				if (!this.settings.home) return;
				const next = { ...$state.snapshot(this.settings.home), useCustomJava: !!path, customJavaExecutable: path || null };
				await this.settings.screen.savePersist(next);
				this.settings.home = next;
				window.dispatchEvent(new Event(PERSIST_EVENT));
			});
		} finally {
			this.saving = false;
		}
	}
}
