import type {
	BundledJavaRowDto,
	HomePersistDto,
	JavaSystemInstallationsDto,
	LaunchVanillaOutcomeDto,
	VanillaCatalogDto
} from '../domain/types';
import type { TauriHomeBridge } from '../infrastructure/TauriHomeBridge';
import { whileActive } from '#lib/stores/activeWork.ts';

export class HomeScreenService {
	constructor(private readonly gateway: TauriHomeBridge) {}

	loadPersist(): Promise<HomePersistDto> {
		return this.gateway.loadPersist();
	}

	savePersist(snapshot: HomePersistDto): Promise<void> {
		return this.gateway.savePersist(snapshot);
	}

	openLauncherDataFolder(): Promise<void> {
		return this.gateway.openLauncherDataFolder();
	}

	openMinecraftGameFolder(): Promise<void> {
		return this.gateway.openMinecraftGameFolder();
	}

	isVersionInstalled(versionId: string): Promise<boolean> {
		return this.gateway.isVersionInstalled(versionId);
	}

	installedVersionIds(): Promise<string[]> {
		return this.gateway.installedVersionIds();
	}

	openVersionFolder(versionId: string): Promise<void> {
		return this.gateway.openVersionFolder(versionId);
	}

	installVanillaVersion(versionId: string): Promise<void> {
		return whileActive({ installing: versionId }, () => this.gateway.installVanillaVersion(versionId));
	}

	launchVanilla(versionId: string, nick: string): Promise<LaunchVanillaOutcomeDto> {
		return this.gateway.launchVanilla(versionId, nick);
	}

	applyOfficialVersionUpdate(baseVersionId: string): Promise<void> {
		return this.gateway.applyOfficialVersionUpdate(baseVersionId);
	}

	declineOfficialVersionUpdate(baseVersionId: string, remoteSha1: string): Promise<void> {
		return this.gateway.declineOfficialVersionUpdate(baseVersionId, remoteSha1);
	}

	loadVersionCatalog(forceRefresh = false): Promise<VanillaCatalogDto> {
		return this.gateway.fetchVanillaVersions(forceRefresh);
	}

	listSystemJava(refresh = false): Promise<JavaSystemInstallationsDto> {
		return this.gateway.listSystemJava(refresh);
	}

	listBundledJava(): Promise<BundledJavaRowDto[]> {
		return this.gateway.listBundledJava();
	}

	removeBundledJava(metaKey: string): Promise<void> {
		return this.gateway.removeBundledJava(metaKey);
	}

	openBundledJavaFolder(metaKey: string): Promise<void> {
		return this.gateway.openBundledJavaFolder(metaKey);
	}

	installJavaRuntime(metaKey: string): Promise<void> {
		return this.gateway.installJavaRuntime(metaKey);
	}

}
