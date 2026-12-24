import { existsSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import {
	MAVEN,
	buildVersion,
	compareMeta,
	download,
	loadForgeWrapper,
	mavenVersions,
	mcOnMaven,
	readIndex,
	splitMaven,
	writeVersion
} from './lib/forge-meta-build.mjs';

const DEFAULT_META = 'E:/IntelliJ/b0b0b0.dev/apps/web/public/launcher/v1/net.minecraftforge';

const fail = (text) => {
	console.error(`\n✖ ${text}\n`);
	process.exit(1);
};

function options() {
	const o = { meta: DEFAULT_META, force: false, words: [] };
	const a = process.argv.slice(2);
	for (let i = 0; i < a.length; i++) {
		if (a[i] === '--meta') o.meta = resolve(a[++i] ?? fail('--meta нужна папка'));
		else if (a[i] === '--force') o.force = true;
		else if (a[i].startsWith('--')) fail(`Не понял параметр ${a[i]}`);
		else o.words.push(a[i]);
	}
	return o;
}

async function buildOne(forge, mc, meta) {
	const installer = await download(`${MAVEN}/${mc}-${forge}/forge-${mc}-${forge}-installer.jar`);
	return buildVersion(forge, mc, installer, loadForgeWrapper(meta));
}

const modern = (mc) => {
	const [major, minor = 0] = mc.split('.').map(Number);
	return major > 1 || (major === 1 && minor >= 13);
};

function missingVersions(meta, versions) {
	const have = new Set(readIndex(meta).versions.map((item) => item.version));
	const missing = new Map();
	for (const item of versions.map(splitMaven)) {
		if (!have.has(item.forge) && !missing.has(item.forge)) missing.set(item.forge, item);
	}
	const all = [...missing.values()];
	return { modern: all.filter((item) => modern(item.mc)), older: all.length - all.filter((item) => modern(item.mc)).length };
}

async function checkOne(forge, versions, meta) {
	const savedFile = join(meta, `${forge}.json`);
	if (!existsSync(savedFile)) return { forge, problems: [`в мете нет ${forge}.json, сверять не с чем`] };
	const built = await buildOne(forge, mcOnMaven(forge, versions), meta);
	const savedText = readFileSync(savedFile, 'utf8');
	const problems = compareMeta(JSON.parse(savedText), JSON.parse(built.text));
	const indexed = readIndex(meta).versions.find((item) => item.version === forge);
	if (!indexed) problems.push('в index.json нет записи о версии');
	else if (indexed.sha256 !== built.indexEntry.sha256) problems.push(`sha256 в index.json ${indexed.sha256}, собрано ${built.indexEntry.sha256}`);
	if (savedText !== built.text && !problems.length) problems.push('JSON совпадает, но байты файла отличаются (отступы или порядок ключей)');
	const counts = JSON.parse(built.text);
	return { forge, problems, libraries: counts.libraries.length, mavenFiles: counts.mavenFiles.length, same: savedText === built.text };
}

async function main() {
	const { meta, force, words } = options();
	const [command, ...rest] = words;
	if (!command) fail('Укажи версию Forge, или команду: missing, new, check');

	if (command === 'missing') {
		const { modern: missing, older } = missingVersions(meta, await mavenVersions());
		console.log(`Нет в мете (Minecraft 1.13 и новее): ${missing.length}`);
		for (const item of missing) console.log(`  ${item.forge}  (Minecraft ${item.mc})`);
		console.log(`Старше 1.13 не собираем: ${older}`);
		return;
	}

	if (command === 'new') {
		const { modern: missing, older } = missingVersions(meta, await mavenVersions());
		const added = [];
		const skipped = [];
		for (const item of missing) {
			try {
				writeVersion(meta, await buildOne(item.forge, item.mc, meta), false);
				added.push(item.forge);
			} catch (error) {
				skipped.push(`${item.forge}: ${error.message}`);
			}
		}
		console.log(`Добавлено: ${added.length}${added.length ? ` (${added.join(', ')})` : ''}`);
		for (const line of skipped) console.log(`Пропущено ${line}`);
		console.log(`Старше 1.13 не трогали: ${older}`);
		return;
	}

	if (command === 'check') {
		if (!rest.length) fail('Укажи версии для сверки: npm run forge:check -- <версия>');
		const versions = await mavenVersions();
		let bad = 0;
		for (const forge of rest) {
			const result = await checkOne(forge, versions, meta).catch((error) => ({ forge, problems: [error.message] }));
			if (result.problems.length) {
				bad++;
				console.log(`✖ ${result.forge}:`);
				for (const problem of result.problems) console.log(`    ${problem}`);
			} else {
				console.log(`✔ ${result.forge}: совпадает с метой (библиотек ${result.libraries}, mavenFiles ${result.mavenFiles}, файл побайтно ${result.same ? 'одинаковый' : 'другой'})`);
			}
		}
		process.exitCode = bad ? 1 : 0;
		return;
	}

	if (rest.length) fail(`Лишние параметры: ${rest.join(' ')}`);
	if (!/^[0-9][0-9A-Za-z.]*$/.test(command)) fail(`Не похоже на версию Forge: ${command}`);
	const mc = mcOnMaven(command, await mavenVersions());
	writeVersion(meta, await buildOne(command, mc, meta), force);
	console.log(`✔ ${command} записан в ${meta}, запись добавлена в index.json`);
}

main().catch((error) => fail(error.message));
