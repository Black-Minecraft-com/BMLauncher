import type { MinecraftVersionBriefDto } from '#lib/packages/home/index.ts';

export type VersionOptionKind = 'release' | 'snapshot' | 'archive' | 'other';

export function loaderFlavorBaseType(versionType: string): string {
	if (versionType.endsWith('-fabric')) return versionType.slice(0, -'-fabric'.length);
	if (versionType.endsWith('-quilt')) return versionType.slice(0, -'-quilt'.length);
	if (versionType.endsWith('-neoforge')) return versionType.slice(0, -'-neoforge'.length);
	if (versionType.endsWith('-forge')) return versionType.slice(0, -'-forge'.length);
	return versionType;
}

export function versionOptionKind(versionType: string): VersionOptionKind {
	const t = loaderFlavorBaseType(versionType);
	if (t === 'release') return 'release';
	if (t === 'snapshot') return 'snapshot';
	if (t === 'old_beta' || t === 'old_alpha') return 'archive';
	return 'other';
}

export function isModLoaderFlavor(versionType: string): boolean {
	return (
		versionType.endsWith('-fabric') ||
		versionType.endsWith('-forge') ||
		versionType.endsWith('-quilt') ||
		versionType.endsWith('-neoforge')
	);
}

export function formatVersionOptionLabel(v: MinecraftVersionBriefDto): string {
	const kind = versionOptionKind(v.versionType);
	if (v.versionType.endsWith('-fabric')) {
		const fabricBase = v.id.endsWith('-fabric') ? v.id.slice(0, -'-fabric'.length) : v.id;
		return `Fabric ${fabricBase}`;
	}
	if (v.versionType.endsWith('-forge')) {
		const forgeBase = v.id.endsWith('-forge') ? v.id.slice(0, -'-forge'.length) : v.id;
		return `Forge ${forgeBase}`;
	}
	if (v.versionType.endsWith('-quilt')) {
		const quiltBase = v.id.endsWith('-quilt') ? v.id.slice(0, -'-quilt'.length) : v.id;
		return `Quilt ${quiltBase}`;
	}
	if (v.versionType.endsWith('-neoforge')) {
		const neoBase = v.id.endsWith('-neoforge') ? v.id.slice(0, -'-neoforge'.length) : v.id;
		return `NeoForge ${neoBase}`;
	}
	if (kind === 'release') return `Версия ${v.id}`;
	if (kind === 'snapshot') return v.id;
	if (kind === 'archive') return `Архив ${v.id}`;
	return v.id;
}
