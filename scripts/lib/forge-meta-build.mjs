import { createHash } from 'node:crypto';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { readZip } from './zip-read.mjs';

export const MAVEN = 'https://maven.minecraftforge.net/net/minecraftforge/forge';
const MAIN_CLASS = 'io.github.zekerzhayard.forgewrapper.installer.Main';
const ORDER = 5;
const CONFLICTS = [{ uid: 'net.neoforged' }, { uid: 'net.fabricmc.fabric-loader' }, { uid: 'org.quiltmc.quilt-loader' }];
const LEGACY_ARGUMENTS =
	'--username ${auth_player_name} --version ${version_name} --gameDir ${game_directory} --assetsDir ${assets_root} --assetIndex ${assets_index_name} --uuid ${auth_uuid} --accessToken ${auth_access_token} --userType ${user_type} --versionType ${version_type}';
const WRAPPER_PREFIX = 'io.github.zekerzhayard:ForgeWrapper:';
const ARTIFACT_FIELDS = ['path', 'sha1', 'size', 'url'];

const digest = (algorithm, data) => createHash(algorithm).update(data).digest('hex');

const sortKeys = (value) => {
	if (Array.isArray(value)) return value.map(sortKeys);
	if (value && typeof value === 'object') return Object.fromEntries(Object.keys(value).sort().map((key) => [key, sortKeys(value[key])]));
	return value;
};

export const toText = (value) => JSON.stringify(sortKeys(value), null, 4);

const timeOf = (text) => new Date(text).toISOString().replace(/\.\d{3}Z$/, '+00:00');

const artifactEntry = (name, artifact) => ({
	name,
	downloads: { artifact: { path: artifact.path, sha1: artifact.sha1, size: artifact.size, url: artifact.url } }
});

export const splitMaven = (version) => {
	const cut = version.indexOf('-');
	return { mc: version.slice(0, cut), forge: version.slice(cut + 1) };
};

export async function download(url) {
	const response = await fetch(url);
	if (!response.ok) throw new Error(`не скачался ${url}: ${response.status}`);
	return Buffer.from(await response.arrayBuffer());
}

export async function mavenVersions() {
	const response = await fetch(`${MAVEN}/maven-metadata.xml`);
	if (!response.ok) throw new Error(`Maven не отдал список версий: ${response.status}`);
	return [...(await response.text()).matchAll(/<version>([^<]+)<\/version>/g)].map((match) => match[1]);
}

export function mcOnMaven(forge, versions) {
	const found = versions.map(splitMaven).filter((item) => item.forge === forge);
	if (found.length !== 1) throw new Error(found.length ? `${forge} на Maven в нескольких вариантах` : `${forge} нет на Maven`);
	return found[0].mc;
}

export function readIndex(meta) {
	return JSON.parse(readFileSync(join(meta, 'index.json'), 'utf8'));
}

export function loadForgeWrapper(meta) {
	for (const { version } of readIndex(meta).versions) {
		const file = join(meta, `${version}.json`);
		if (!existsSync(file)) continue;
		const library = (JSON.parse(readFileSync(file, 'utf8')).libraries ?? []).find((item) => item.name.startsWith(WRAPPER_PREFIX));
		if (library) return library;
	}
	throw new Error('в папке меты нет ни одного файла с ForgeWrapper, взять его не из чего');
}

export function buildVersion(forge, mc, installer, wrapper) {
	const zip = readZip(installer);
	const profile = JSON.parse(zip.read('install_profile.json'));
	const version = JSON.parse(zip.read('version.json'));
	const game = version.arguments?.game;
	if (!profile.libraries || !Array.isArray(game) || !game.every((arg) => typeof arg === 'string') || !version.releaseTime) {
		throw new Error('старый формат установщика: нет install_profile.libraries, version.arguments.game или releaseTime');
	}
	if (profile.minecraft !== mc || version.inheritsFrom !== mc) throw new Error(`установщик про другую версию Minecraft: ${profile.minecraft}`);
	const releaseTime = timeOf(version.releaseTime);
	const requires = [{ equals: mc, uid: 'net.minecraft' }];
	const installerEntry = artifactEntry(`net.minecraftforge:forge:${mc}-${forge}:installer`, {
		sha1: digest('sha1', installer),
		size: installer.length,
		url: `${MAVEN}/${mc}-${forge}/forge-${mc}-${forge}-installer.jar`
	});
	const text = toText({
		conflicts: CONFLICTS,
		formatVersion: 1,
		libraries: [
			wrapper,
			...version.libraries.filter((lib) => lib.downloads?.artifact?.url).map((lib) => artifactEntry(lib.name, lib.downloads.artifact))
		],
		mainClass: MAIN_CLASS,
		mavenFiles: [installerEntry, ...profile.libraries.map((lib) => artifactEntry(lib.name, lib.downloads.artifact))],
		minecraftArguments: `${LEGACY_ARGUMENTS} ${game.join(' ')} --fml.forgeGroup net.minecraftforge --fml.forgeVersion ${forge} --fml.mcVersion ${mc}`,
		name: 'Forge',
		order: ORDER,
		releaseTime,
		requires,
		uid: 'net.minecraftforge',
		version: forge
	});
	return {
		file: `${forge}.json`,
		text,
		indexEntry: {
			conflicts: CONFLICTS,
			recommended: false,
			releaseTime,
			requires,
			sha256: digest('sha256', text),
			version: forge
		}
	};
}

export function writeVersion(meta, built, force) {
	const index = readIndex(meta);
	const { version, releaseTime } = built.indexEntry;
	const file = join(meta, built.file);
	if ((existsSync(file) || index.versions.some((item) => item.version === version)) && !force) {
		throw new Error(`${version} уже есть в мете, перезаписать можно с --force`);
	}
	index.versions = index.versions.filter((item) => item.version !== version);
	const at = index.versions.findIndex((item) => Date.parse(item.releaseTime) < Date.parse(releaseTime));
	index.versions.splice(at < 0 ? index.versions.length : at, 0, built.indexEntry);
	writeFileSync(file, built.text);
	writeFileSync(join(meta, 'index.json'), toText(index));
	writeFileSync(join(meta, '1.json'), toText(index));
}

const short = (value) => toText(value).replace(/\s+/g, ' ').slice(0, 160);

function compareLibraries(key, saved, ours) {
	const problems = [];
	const metaNames = saved.map((lib) => lib.name);
	const ourNames = ours.map((lib) => lib.name);
	const onlyMeta = metaNames.filter((name) => !ourNames.includes(name));
	const onlyOurs = ourNames.filter((name) => !metaNames.includes(name));
	if (onlyMeta.length) problems.push(`${key}: нет у нас: ${onlyMeta.join(', ')}`);
	if (onlyOurs.length) problems.push(`${key}: лишнее у нас: ${onlyOurs.join(', ')}`);
	if (!onlyMeta.length && !onlyOurs.length && metaNames.join('\n') !== ourNames.join('\n')) problems.push(`${key}: тот же набор, но другой порядок`);
	for (const lib of saved) {
		const our = ours.find((item) => item.name === lib.name);
		if (!our) continue;
		for (const field of ARTIFACT_FIELDS) {
			const a = lib.downloads?.artifact?.[field];
			const b = our.downloads?.artifact?.[field];
			if (a !== b) problems.push(`${key} ${lib.name}: ${field} в мете ${a}, собрано ${b}`);
		}
	}
	return problems;
}

export function compareMeta(saved, ours) {
	const problems = [];
	for (const key of [...new Set([...Object.keys(saved), ...Object.keys(ours)])].sort()) {
		if (key === 'libraries' || key === 'mavenFiles') continue;
		if (toText(saved[key]) !== toText(ours[key])) problems.push(`${key}: в мете ${short(saved[key])}, собрано ${short(ours[key])}`);
	}
	problems.push(...compareLibraries('libraries', saved.libraries ?? [], ours.libraries ?? []));
	problems.push(...compareLibraries('mavenFiles', saved.mavenFiles ?? [], ours.mavenFiles ?? []));
	return problems;
}
