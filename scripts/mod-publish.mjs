import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const SITE = 'https://playbm.app';
const BASE = `${SITE}/files/mod`;
const LOADERS = [
	{ loader: 'fabric', task: 'singles' },
	{ loader: 'forge', task: 'singlesForge' },
	{ loader: 'neoforge', task: 'singlesNeoforge' }
];
const QUILT_GAMES = 'https://meta.quiltmc.org/v3/versions/game';
const QUILT_AS_FABRIC = [
	['0.16.4', '0.26.4'],
	['0.16.9', '0.27.1'],
	['0.16.10', '0.28.1'],
	['0.16.14', '0.29.0'],
	['0.17.2', '0.29.2'],
	['0.19.2', '0.30.0'],
	['0.19.5', '0.30.2']
];
const BUCKET = 'playbm-files';
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const MOD = resolve(process.env.BM_MOD ?? join(ROOT, '../blau-cosmetics'));
const WWW = resolve(process.env.BM_WWW ?? join(ROOT, '../playbm.app'));
const KEY = resolve(process.env.BM_UPDATE_KEY ?? join(homedir(), '.tauri', 'bm-launcher.key'));

const fail = (text) => {
	console.error(`\n✖ ${text}\n`);
	process.exit(1);
};
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const properties = (file) => Object.fromEntries(readFileSync(file, 'utf8').split(/\r?\n/).filter(Boolean).map((line) => line.split(/=(.*)/s)));

function canonical(list) {
	const lines = list.files.map(({ file, loader, size, sha256, games }) => {
		const names = Object.keys(games).sort();
		return `${file}|${loader}|${size}|${sha256}|${names.map((game) => `${game}=${games[game]}`).join(',')}\n`;
	});
	return `bm-mod 1\n${list.version}\n${lines.join('')}`;
}

function collect() {
	const version = properties(join(MOD, 'gradle.properties')).mod_version.trim();
	const files = [];
	for (const { loader, task } of LOADERS) {
		for (const module of readdirSync(join(MOD, loader))) {
			const about = join(MOD, loader, module, 'gradle.properties');
			if (!existsSync(about)) continue;
			const { covers, min_loader } = properties(about);
			const path = join(MOD, 'build/libs', `blau-cosmetics-${loader}-${version}-${module}.jar`);
			if (!existsSync(path)) fail(`Нет ${path}: запусти gradlew ${task} в ${MOD}`);
			const bytes = readFileSync(path);
			const games = Object.fromEntries(covers.split(',').map((game) => [game.trim(), min_loader.trim()]));
			files.push({ path, file: `bm-cosmetics-${version}-${loader}-${module}.jar`, loader, games, size: bytes.length, sha256: sha256(bytes) });
		}
	}
	const order = (entry) => Object.keys(entry.games)[0];
	files.sort((a, b) => order(a).localeCompare(order(b), 'en', { numeric: true }));
	return { version, files };
}

async function quilted(files) {
	const reply = await fetch(QUILT_GAMES);
	if (!reply.ok) fail(`Quilt не отдал список версий: ${reply.status}`);
	const known = new Set((await reply.json()).filter((game) => game.stable).map((game) => game.version));
	return files.flatMap((entry) => {
		if (entry.loader !== 'fabric') return [];
		const games = Object.entries(entry.games).flatMap(([game, fabric]) => {
			const min = QUILT_AS_FABRIC.find(([as]) => as.localeCompare(fabric, 'en', { numeric: true }) >= 0)?.[1];
			return known.has(game) && min ? [[game, min]] : [];
		});
		return games.length ? [{ ...entry, loader: 'quilt', games: Object.fromEntries(games) }] : [];
	});
}

function sign(text, dir) {
	if (!existsSync(KEY)) fail(`Нет ключа подписи ${KEY}`);
	const path = join(dir, 'list.txt');
	writeFileSync(path, text);
	const env = { ...process.env, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? '' };
	delete env.TAURI_SIGNING_PRIVATE_KEY;
	const done = spawnSync(process.execPath, [join(ROOT, 'node_modules/@tauri-apps/cli/tauri.js'), 'signer', 'sign', '-f', KEY, path], { cwd: ROOT, env, encoding: 'utf8' });
	if (done.status !== 0 || !existsSync(`${path}.sig`)) fail(`Список не подписался\n${done.stderr}`);
	return readFileSync(`${path}.sig`, 'utf8').trim();
}

function wrangler(args) {
	const list = ['--yes', 'wrangler', 'r2', 'object', ...args, '--remote'];
	const shell = process.platform === 'win32';
	return spawnSync('npx', shell ? list.map((part) => (/\s/.test(part) ? `"${part}"` : part)) : list, { cwd: WWW, shell, encoding: 'utf8' });
}

function erase(name) {
	const list = ['--yes', 'wrangler', 'r2', 'object', 'delete', `${BUCKET}/mod/${name}`, '--remote'];
	const shell = process.platform === 'win32';
	return new Promise((done) => {
		const child = spawn('npx', list, { cwd: WWW, shell, stdio: ['ignore', 'ignore', 'pipe'] });
		let error = '';
		child.stderr.on('data', (chunk) => (error += chunk));
		child.on('close', (code) => done(code === 0 ? null : error || `код ${code}`));
	});
}

function upload(path, name, type) {
	const done = wrangler(['put', `${BUCKET}/mod/${name}`, '--file', path, '--content-type', type]);
	if (done.status !== 0) fail(`${name} не загрузился (npx wrangler login?)\n${done.stderr}`);
}

function git(args) {
	return spawnSync('git', ['-C', MOD, ...args], { encoding: 'utf8', maxBuffer: 1 << 28 }).stdout ?? '';
}

function versions() {
	const seen = new Map();
	let commit = null;
	for (const line of git(['log', '--format=@%H', '-p', '--', 'gradle.properties']).split(/\r?\n/)) {
		if (line.startsWith('@')) commit = line.slice(1);
		const found = /^\+mod_version=(.+)$/.exec(line);
		if (found && !seen.has(found[1].trim())) seen.set(found[1].trim(), commit);
	}
	return [...seen.entries()];
}

function modules(commit) {
	return git(['ls-tree', '-r', '--name-only', commit, '--', ...LOADERS.map(({ loader }) => loader)])
		.split(/\r?\n/)
		.map((path) => /^(fabric|forge|neoforge)\/([^/]+)\/gradle\.properties$/.exec(path))
		.filter(Boolean)
		.map(([, loader, module]) => `${loader}-${module}`);
}

async function prune(version) {
	const all = versions();
	const at = all.findIndex(([known]) => known === version);
	if (at < 0) return 0;
	const now = modules('HEAD');
	const names = [];
	for (const [old, commit] of all.slice(at + 2)) {
		for (const part of new Set([...modules(commit), ...now])) {
			const name = `bm-cosmetics-${old}-${part}.jar`;
			if ((await stubborn(() => fetch(`${BASE}/${name}`, { method: 'HEAD' }))).ok) names.push(name);
		}
	}
	const queue = [...names];
	const failed = [];
	await Promise.all(
		Array.from({ length: 8 }, async () => {
			for (let name = queue.shift(); name; name = queue.shift()) {
				const error = await erase(name);
				if (error) failed.push(name);
				else console.log(`✔ удалён ${name}`);
			}
		})
	);
	if (failed.length) fail(`Не удалились: ${failed.join(', ')}`);
	return names.length;
}

async function stubborn(task) {
	for (let left = 6; ; left--) {
		try {
			return await task();
		} catch (error) {
			if (left === 0) throw error;
			await new Promise((done) => setTimeout(done, 4000));
		}
	}
}

async function online(entry) {
	return stubborn(async () => {
		const reply = await fetch(`${BASE}/${entry.file}`);
		if (reply.status === 404) return null;
		if (!reply.ok) throw new Error(`${entry.file}: сайт ответил ${reply.status}`);
		return sha256(Buffer.from(await reply.arrayBuffer()));
	});
}

if (process.argv.includes('--prune')) {
	const version = properties(join(MOD, 'gradle.properties')).mod_version.trim();
	console.log(`\nУдалено старых файлов: ${await prune(version)}`);
	process.exit(0);
}

async function settled(entry) {
	for (let i = 0; i < 10; i++) {
		if ((await online(entry)) === entry.sha256) return true;
		await new Promise((done) => setTimeout(done, 3000));
	}
	return false;
}

const { version, files } = collect();
const quilt = await quilted(files);
const list = { version, base: BASE, files: [...files, ...quilt].map(({ path, ...entry }) => entry) };
const dir = mkdtempSync(join(tmpdir(), 'bm-mod-'));
list.signature = sign(canonical(list), dir);

for (const entry of files) {
	const there = await online(entry);
	if (there && there !== entry.sha256) fail(`${entry.file} уже выложен с другим содержимым: подними mod_version в ${MOD}`);
	if (!there) upload(entry.path, entry.file, 'application/java-archive');
	if (!there && !(await settled(entry))) fail(`${entry.file} на сайте не совпал с собранным`);
	console.log(`✔ ${entry.file}: ${(entry.size / 1048576).toFixed(1)} МБ${there ? ', уже на месте' : ''}`);
}

writeFileSync(join(dir, 'list.json'), JSON.stringify(list, null, '\t') + '\n');
upload(join(dir, 'list.json'), 'list.json', 'application/json');
rmSync(dir, { recursive: true, force: true });
const live = await stubborn(async () => (await fetch(`${SITE}/api/mod?check=${Date.now()}`)).json());
if (live.signature !== list.signature) fail('Список на сайте не обновился');
console.log(`\nМод ${version} выложен: ${files.length} файлов, Quilt на ${quilt.flatMap(({ games }) => Object.keys(games)).length} версиях, ${SITE}/api/mod`);
console.log(`Удалено старых файлов: ${await prune(version)}`);
