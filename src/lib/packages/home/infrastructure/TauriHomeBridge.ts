import type { TauriCommandRunner } from '#lib/packages/core-bridge/index.ts';
import type {
	BundledJavaRowDto,
	HomePersistDto,
	JavaSystemInstallationsDto,
	LaunchVanillaOutcomeDto,
	VanillaCatalogDto
} from '../domain/types';

export class TauriHomeBridge {
	constructor(private readonly runner: TauriCommandRunner) {}

	loadPersist(): Promise<HomePersistDto> {
		return this.runner.run<HomePersistDto>('home_load');
	}

	savePersist(state: HomePersistDto): Promise<void> {
		return this.runner.run('home_save', { state });
	}

	openLauncherDataFolder(): Promise<void> {
		return this.runner.run('launcher_open_data_folder');
	}

	openMinecraftGameFolder(): Promise<void> {
		return this.runner.run('launcher_open_minecraft_game_folder');
	}

	isVersionInstalled(versionId: string): Promise<boolean> {
		return this.runner.run<boolean>('launcher_version_installed', { versionId });
	}

	installedVersionIds(): Promise<string[]> {
		return this.runner.run<string[]>('launcher_installed_version_ids');
	}

	openVersionFolder(versionId: string): Promise<void> {
		return this.runner.run('launcher_open_version_folder', { versionId });
	}

	installVanillaVersion(versionId: string): Promise<void> {
		return this.runner.run('minecraft_install_vanilla', { versionId });
	}

	launchVanilla(versionId: string, nick: string): Promise<LaunchVanillaOutcomeDto> {
		return this.runner.run<LaunchVanillaOutcomeDto>('minecraft_launch_vanilla', { versionId, nick });
	}

	applyOfficialVersionUpdate(baseVersionId: string): Promise<void> {
		return this.runner.run('minecraft_apply_official_version_update', { baseVersionId });
	}

	declineOfficialVersionUpdate(baseVersionId: string, remoteSha1: string): Promise<void> {
		return this.runner.run('minecraft_decline_official_version_update', {
			baseVersionId,
			remoteSha1
		});
	}

	fetchVanillaVersions(forceRefresh = false): Promise<VanillaCatalogDto> {
		return this.runner.run<VanillaCatalogDto>('minecraft_fetch_versions', {
			forceRefresh
		});
	}

	listSystemJava(refresh = false): Promise<JavaSystemInstallationsDto> {
		return this.runner.run<JavaSystemInstallationsDto>('java_list_system_installations', { refresh });
	}

	listBundledJava(): Promise<BundledJavaRowDto[]> {
		return this.runner.run<BundledJavaRowDto[]>('java_list_bundled_runtimes');
	}

	removeBundledJava(metaKey: string): Promise<void> {
		return this.runner.run('java_remove_bundled_runtime', { metaKey });
	}

	openBundledJavaFolder(metaKey: string): Promise<void> {
		return this.runner.run('java_open_bundled_runtime_folder', { metaKey });
	}

	installJavaRuntime(metaKey: string): Promise<void> {
		return this.runner.run('java_install_runtime', { metaKey });
	}

}
