import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { ASSETS, LISTS, buildLauncherCatalog } from './lib/cosmetics-build.mjs';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SITE_URL = 'https://b0b0b0.dev/cosmetics';
const QUIET = ['-c', 'core.safecrlf=false'];
const HEADERS = ['/cosmetics/*', '  Access-Control-Allow-Origin: *', '  Cache-Control: no-cache', ''];

const fail = (text) => {
	console.error(`\n✖ ${text}\n`);
	process.exit(1);
};
const sha256 = (file) => createHash('sha256').update(readFileSync(file)).digest('hex');

function options() {
	const o = { dry: false, mod: null, site: null, min: null, out: join(ROOT, 'build/cosmetics-site') };
	const a = process.argv.slice(2);
	for (let i = 0; i < a.length; i++) {
		if (a[i] === '--dry') o.dry = true;
		else if (a[i] === '--min-mod') o.min = a[++i];
		else if (a[i] === '--mod') o.mod = a[++i];
		else if (a[i] === '--site') o.site = a[++i];
		else if (a[i] === '--out') o.out = resolve(a[++i]);
		else fail(`Не понял параметр ${a[i]}`);
	}
	if (o.min !== null && !/^\d+\.\d+\.\d+$/.test(o.min)) fail(`--min-mod — версия вида 1.2.3, а не ${o.min}`);
	o.mod = resolve(o.mod ?? process.env.BM_MOD ?? join(ROOT, '../blau-cosmetics'));
	o.site = resolve(o.site ?? process.env.BM_SITE ?? 'E:/IntelliJ/b0b0b0.dev');
	return o;
}

function walk(dir) {
	return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? walk(join(dir, entry.name)) : [join(dir, entry.name)]));
}

function hashes(dir) {
	return Object.fromEntries(
		walk(dir)
			.map((file) => relative(dir, file).replaceAll('\\', '/'))
			.sort()
			.map((path) => [path, sha256(join(dir, path))])
	);
}

function stamp() {
	return new Date().toISOString().replace(/\.\d{3}Z$/, 'Z').replace(/[-:]/g, '');
}

function assemble(o) {
	const assets = join(o.mod, ASSETS);
	if (!existsSync(join(assets, 'cosmetics'))) fail(`Нет ${join(assets, 'cosmetics')}: укажи мод через --mod или BM_MOD`);
	rmSync(o.out, { recursive: true, force: true });
	mkdirSync(o.out, { recursive: true });
	const files = [];
	for (const id of readdirSync(join(assets, 'cosmetics'))) {
		for (const file of walk(join(assets, 'cosmetics', id))) files.push(relative(assets, file).replaceAll('\\', '/'));
	}
	files.push(...LISTS);
	for (const path of files) {
		mkdirSync(dirname(join(o.out, path)), { recursive: true });
		copyFileSync(join(assets, path), join(o.out, path));
	}
	const count = buildLauncherCatalog(o.mod, join(o.out, 'launcher'));
	const modFiles = {};
	for (const path of files.sort()) modFiles[path] = sha256(join(o.out, path));
	const index = { version: stamp(), mod: o.min, files: modFiles, launcher: hashes(join(o.out, 'launcher')) };
	writeFileSync(join(o.out, 'index.json'), JSON.stringify(index, null, '\t') + '\n');
	return { index, count };
}

function verify(dir) {
	const index = JSON.parse(readFileSync(join(dir, 'index.json'), 'utf8'));
	let bad = 0;
	for (const [group, base] of [['files', ''], ['launcher', 'launcher/']]) {
		for (const [path, hash] of Object.entries(index[group])) {
			if (!existsSync(join(dir, base + path)) || sha256(join(dir, base + path)) !== hash) {
				console.error(`  ✖ ${base}${path}`);
				bad++;
			}
		}
	}
	const listed = new Set([...Object.keys(index.files), ...Object.keys(index.launcher).map((path) => `launcher/${path}`), 'index.json']);
	for (const file of walk(dir)) {
		if (!listed.has(relative(dir, file).replaceAll('\\', '/'))) {
			console.error(`  ✖ лишний ${relative(dir, file)}`);
			bad++;
		}
	}
	if (bad) fail('Собранный каталог не сходится с index.json');
}

function git(cwd, args) {
	const done = spawnSync('git', [...QUIET, ...args], { cwd, encoding: 'utf8', env: { ...process.env, SITE_NO_BUMP: '1' } });
	if (done.status !== 0) fail(`git ${args.join(' ')} упал\n${done.stderr}`);
	return done.stdout.trim();
}

function ensureHeaders(site) {
	const path = join(site, 'apps/web/public/_headers');
	const text = existsSync(path) ? readFileSync(path, 'utf8') : '';
	if (text.includes('/cosmetics/*')) return;
	writeFileSync(path, `${text.replace(/\s*$/, '')}\n\n${HEADERS.join('\n')}`);
}

function publish(o, index) {
	const target = join(o.site, 'apps/web/public/cosmetics');
	if (!existsSync(join(o.site, '.git'))) fail(`${o.site} — не репозиторий сайта, укажи --site или BM_SITE`);
	if (git(o.site, ['status', '--porcelain', '--', 'apps/web/public/cosmetics', 'apps/web/public/_headers'])) fail(`В ${o.site} есть незакоммиченное в cosmetics или _headers, разберись с ним сначала`);
	if (!git(o.site, ['check-attr', 'text', '--', 'apps/web/public/cosmetics/index.json']).endsWith('text: unset')) fail(`В ${o.site}/.gitattributes нет строки «apps/web/public/cosmetics/** -text»: без неё git меняет переводы строк и sha256 в моде не сходятся`);
	rmSync(target, { recursive: true, force: true });
	for (const file of walk(o.out)) {
		const path = relative(o.out, file);
		if (path === 'index.json') continue;
		mkdirSync(dirname(join(target, path)), { recursive: true });
		copyFileSync(file, join(target, path));
	}
	ensureHeaders(o.site);
	const paths = ['apps/web/public/cosmetics', 'apps/web/public/_headers'];
	git(o.site, ['add', '-A', '--', ...paths]);
	if (git(o.site, ['status', '--porcelain', '--', ...paths])) {
		git(o.site, ['commit', '-q', '-m', `Косметика ${index.version}: файлы`, '--', ...paths]);
		git(o.site, ['push', '-q']);
		console.log('✔ Файлы запушены');
	} else console.log('✔ Файлы уже на месте');
	copyFileSync(join(o.out, 'index.json'), join(target, 'index.json'));
	git(o.site, ['add', '-A', '--', 'apps/web/public/cosmetics/index.json']);
	git(o.site, ['commit', '-q', '-m', `Косметика ${index.version}: каталог`, '--', 'apps/web/public/cosmetics/index.json']);
	git(o.site, ['push', '-q']);
	console.log('✔ index.json запушен');
}

async function live(index) {
	for (let i = 0; i < 60; i++) {
		try {
			const reply = await fetch(`${SITE_URL}/index.json?check=${Date.now()}`, { cache: 'no-store' });
			if (reply.ok && (await reply.json()).version === index.version) return true;
		} catch {}
		await new Promise((done) => setTimeout(done, 10000));
	}
	return false;
}

const o = options();
const { index, count } = assemble(o);
verify(o.out);
console.log(`Версия ${index.version}: вещей ${count}, файлов мода ${Object.keys(index.files).length}, файлов лаунчера ${Object.keys(index.launcher).length}, мод: ${index.mod ?? 'любой'}`);
console.log(`Собрано в ${o.out}`);
if (o.dry) process.exit(0);
publish(o, index);
console.log((await live(index)) ? `\n✔ ${SITE_URL}/index.json отдаёт ${index.version}` : `\n⚠ За 10 минут ${SITE_URL}/index.json не обновился: проверь деплой b0b0b0.dev`);
