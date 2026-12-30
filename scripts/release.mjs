import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync, copyFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { noteGroups } from '../src/lib/ui/noteGroups.ts';
import { sendRelease } from './discord.mjs';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SITE_URL = 'https://b0b0b0.dev/launcher';
const WWW_URL = 'https://playbm.app';
const NOTES = 'release-notes.json';
const WHATS_NEW = 'src-tauri/whats-new.json';
const SCAN = 'src/lib/scan.json';
const BUILD_REPO = 'Black-Minecraft-com/BMLauncher';
const RELEASES = `https://github.com/${BUILD_REPO}/releases/download`;
const READY = join(ROOT, 'src-tauri', 'target', 'publish');
const BUILD_KEYS = ['BM_CURSEFORGE_KEY', 'BM_GOOGLE_CLIENT_ID', 'BM_GOOGLE_CLIENT_SECRET', 'BM_DROPBOX_CLIENT_ID', 'BM_YANDEX_CLIENT_ID'];
const VT_PLAIN_LIMIT = 32_000_000;
const INSTALLER = 'BM-Launcher-setup.exe';
const SOLO = { file: 'BM-Launcher.exe', built: 'BM-Launcher-portable.exe', route: '/download/portable', target: 'windows-x86_64-portable' };
const SITE_REDIRECTS = [
	['/launcher/download', `${WWW_URL}/download`],
	[`/launcher/${INSTALLER}`, `${WWW_URL}/download`],
	['/launcher/download/linux', `${WWW_URL}/download/linux`]
];

function args() {
	const a = process.argv.slice(2);
	const o = { bump: 'patch', version: null, required: false, push: false, site: null, www: null, key: null, dirty: false, linux: true, mac: true, publish: false, virustotal: false, local: false };
	for (let i = 0; i < a.length; i++) {
		const v = a[i];
		if (v === '--required') o.required = true;
		else if (v === '--push') o.push = true;
		else if (v === '--publish') o.publish = true;
		else if (v === '--virustotal') o.virustotal = true;
		else if (v === '--no-push') o.push = false;
		else if (v === '--dirty') o.dirty = true;
		else if (v === '--local') o.local = true;
		else if (v === '--no-linux') o.linux = false;
		else if (v === '--no-mac') o.mac = false;
		else if (v === '--mac') o.macOnly = true;
		else if (v === '--linux') o.linuxOnly = true;
		else if (v === '--bump') o.bump = a[++i];
		else if (v === '--version') o.version = a[++i];
		else if (v === '--run') o.run = a[++i];
		else if (v === '--site') o.site = a[++i];
		else if (v === '--www') o.www = a[++i];
		else if (v === '--key') o.key = a[++i];
		else if (['patch', 'minor', 'major'].includes(v)) o.bump = v;
		else fail(`Не понял параметр ${v}`);
	}
	if (!['patch', 'minor', 'major'].includes(o.bump)) fail(`--bump бывает patch, minor или major, а не ${o.bump}`);
	if (o.run !== undefined && !/^\d+$/.test(o.run ?? '')) fail('--run — это номер сборки на GitHub, цифры из ссылки …/actions/runs/<номер>');
	if (o.version && !/^\d+\.\d+\.\d+$/.test(o.version)) fail(`Версия должна быть вида 1.2.3, а не ${o.version}`);
	o.site = resolve(o.site ?? process.env.BM_SITE ?? 'E:/IntelliJ/b0b0b0.dev');
	o.www = resolve(o.www ?? process.env.BM_WWW ?? 'E:/projects/playbm.app');
	o.key = resolve(o.key ?? process.env.BM_UPDATE_KEY ?? join(homedir(), '.tauri', 'bm-launcher.key'));
	return o;
}

function fail(msg) {
	console.error(`\n✖ ${msg}\n`);
	process.exit(1);
}

function step(msg) {
	console.log(`\n▸ ${msg}`);
}

function run(cmd, list, opts = {}) {
	const r = spawnSync(cmd, list, { cwd: ROOT, stdio: 'inherit', ...opts });
	if (r.status !== 0) fail(`Команда упала: ${cmd} ${list.join(' ')}`);
}

function tauri(list, opts = {}) {
	run(process.execPath, [join(ROOT, 'node_modules', '@tauri-apps', 'cli', 'tauri.js'), ...list], opts);
}

function out(cmd, list, cwd = ROOT) {
	const r = spawnSync(cmd, list, { cwd, encoding: 'utf8' });
	if (r.status !== 0) fail(`Команда упала: ${cmd} ${list.join(' ')}\n${r.stderr}`);
	return r.stdout.trim();
}

function ghBin() {
	const win = 'C:/Program Files/GitHub CLI/gh.exe';
	return process.platform === 'win32' && existsSync(win) ? win : 'gh';
}

function gh(list, opts = {}) {
	return spawnSync(ghBin(), [...list, '-R', BUILD_REPO], { cwd: ROOT, encoding: 'utf8', ...opts });
}

function clock(ms) {
	const s = Math.round(ms / 1000);
	return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
}

function mib(bytes) {
	return (bytes / 1048576).toFixed(1);
}

function dirBytes(dir) {
	if (!existsSync(dir)) return 0;
	let total = 0;
	for (const n of readdirSync(dir, { withFileTypes: true })) {
		const p = join(dir, n.name);
		total += n.isDirectory() ? dirBytes(p) : statSync(p).size;
	}
	return total;
}

const SPIN = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

function ticker(render) {
	const tty = !!process.stdout.isTTY;
	let frame = 0;
	let printed = 0;
	const draw = () => {
		const text = render();
		if (tty) {
			const width = Math.max(20, (process.stdout.columns || 100) - 4);
			const line = `${SPIN[frame++ % SPIN.length]} ${text}`;
			process.stdout.write(`\r\x1b[2K  ${line.length > width ? line.slice(0, width - 1) + '…' : line}`);
		} else if (Date.now() - printed >= 10000) {
			console.log(`  … ${text}`);
			printed = Date.now();
		}
	};
	const id = setInterval(draw, 100);
	draw();
	return (final) => {
		clearInterval(id);
		if (tty) process.stdout.write('\r\x1b[2K');
		if (final) console.log(`  ${final}`);
	};
}

function live(label, cmd, list, opts = {}, { bytes = null } = {}) {
	const started = Date.now();
	let size = 0;
	let speed = 0;
	let sampleAt = started;
	let sampleSize = 0;
	const render = () => {
		const now = Date.now();
		if (bytes && now - sampleAt >= 1000) {
			size = bytes();
			speed = (size - sampleSize) / ((now - sampleAt) / 1000);
			sampleAt = now;
			sampleSize = size;
		}
		const parts = [label, clock(now - started)];
		if (bytes) parts.push(size ? `${mib(size)} МБ · ${mib(Math.max(0, speed))} МБ/с` : 'ждём первые байты');
		return parts.join(' · ');
	};
	const stop = ticker(render);
	return new Promise((done) => {
		let stderr = '';
		const child = spawn(cmd, list, { cwd: ROOT, stdio: ['ignore', 'ignore', 'pipe'], ...opts });
		child.stderr?.on('data', (d) => (stderr += d));
		let ended = false;
		const finish = (status) => {
			if (ended) return;
			ended = true;
			stop();
			done({ status, stderr: stderr.trim(), ms: Date.now() - started });
		};
		child.on('error', (e) => {
			stderr += String(e);
			finish(1);
		});
		child.on('close', (code) => finish(code ?? 1));
	});
}

async function watchRun(id, name = 'Linux') {
	let state = 'спрашиваю GitHub';
	let since = Date.now();
	const stop = ticker(() => `сборка ${name} · ${clock(Date.now() - since)} · ${state}`);
	for (;;) {
		const r = gh(['run', 'view', id, '--json', 'status,conclusion,createdAt,jobs']);
		if (r.status === 0) {
			const run = JSON.parse(r.stdout || '{}');
			const job = (run.jobs ?? []).find((j) => j.status !== 'completed') ?? run.jobs?.[0];
			const start = Date.parse(job?.startedAt || run.createdAt || '');
			if (start) since = start;
			if (run.status === 'completed') {
				const ok = run.conclusion === 'success';
				stop(`${ok ? '✔' : '✘'} Сборка ${name} ${ok ? 'готова' : `закончилась: ${run.conclusion}`} за ${clock(Date.now() - since)}`);
				return ok;
			}
			const steps = job?.steps ?? [];
			const now = steps.find((x) => x.status === 'in_progress');
			const doneCount = steps.filter((x) => x.status === 'completed').length;
			state = run.status === 'queued' || !now ? 'ждёт свободную машину на GitHub' : `шаг ${doneCount + 1}/${steps.length}: ${now.name}`;
		} else {
			state = 'GitHub не ответил, спрошу ещё раз';
		}
		await new Promise((ok) => setTimeout(ok, 8000));
	}
}

function pause(ms) {
	Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
}

async function downloadArtifact(label, id, artifact, tmp) {
	let got;
	for (let attempt = 1; attempt <= 4; attempt++) {
		rmSync(tmp, { recursive: true, force: true });
		got = await live(attempt === 1 ? label : `${label}, попытка ${attempt}`, ghBin(), ['run', 'download', id, '-n', artifact, '-D', tmp, '-R', BUILD_REPO], {}, { bytes: () => dirBytes(tmp) });
		if (got.status === 0) return got;
		console.log(`  ⚠ Оборвалось (${(got.stderr || '').trim().split('\n').pop()}) — пробую ещё раз`);
		pause(5000 * attempt);
	}
	return got;
}

function setRedirects(path, rules) {
	const kept = (existsSync(path) ? readFileSync(path, 'utf8') : '')
		.split(/\r?\n/)
		.filter((l) => l.trim() && !rules.some(([from]) => l.trim().startsWith(`${from} `)));
	writeFileSync(path, [...rules.map(([from, to]) => `${from} ${to} 302`), ...kept].join('\n') + '\n');
}

const QUIET = ['-c', 'core.safecrlf=false'];

function bumpSiteVersion(cwd) {
	const p = join(cwd, 'package.json');
	const text = readFileSync(p, 'utf8');
	const now = /"version"\s*:\s*"(\d+)\.(\d+)\.(\d+)"/.exec(text);
	if (!now) return null;
	const next = `${now[1]}.${now[2]}.${Number(now[3]) + 1}`;
	writeFileSync(p, text.replace(/("version"\s*:\s*")[^"]+(")/, `$1${next}$2`));
	console.log(`  Версия сайта ${now[1]}.${now[2]}.${now[3]} → ${next}`);
	return 'package.json';
}

function commit(cwd, message, rel) {
	const env = { ...process.env, SITE_NO_BUMP: '1' };
	run('git', [...QUIET, 'add', '-A', '--', ...rel], { cwd, env });
	if (spawnSync('git', ['diff', '--cached', '--quiet', '--', ...rel], { cwd }).status === 0) {
		console.log(`  ${basename(cwd)}: нечего коммитить — уже на месте`);
		return false;
	}
	const files = [...rel];
	if (existsSync(join(cwd, 'scripts', 'bump-version.mjs')) && bumpSiteVersion(cwd)) {
		files.push('package.json');
		run('git', [...QUIET, 'add', '--', 'package.json'], { cwd, env });
	}
	run('git', [...QUIET, 'commit', '-q', '-m', message, '--', ...files], { cwd, env });
	return true;
}

async function waitLive(what, url, ok) {
	step(`Жду, пока playbm.app начнёт отдавать ${what} (обычно минута-две)`);
	for (let i = 0; i < 60; i++) {
		try {
			const r = await fetch(url, { method: 'HEAD', redirect: 'manual', cache: 'no-store' });
			if (ok(r)) return true;
		} catch {}
		pause(10000);
	}
	console.log(`  ⚠ За 10 минут ${url} так и не заработал.`);
	return false;
}

const fileUrl = (version, file) => `${RELEASES}/v${version}/${file}`;

function redirectsTo(from, url) {
	return waitLive(`ссылку ${from}`, `${WWW_URL}${from}`, (r) => r.status >= 300 && r.status < 400 && r.headers.get('location') === url);
}

const sha256 = (path) => createHash('sha256').update(readFileSync(path)).digest('hex');

const ORIGIN = `## Where the files come from\n\nBuilt by GitHub Actions from [this code](https://github.com/${BUILD_REPO}). The Windows installer has no digital signature yet, so Windows may show a warning when you start it. [Privacy policy](${WWW_URL}/privacy)\n`;

function releaseNotes(o, version) {
	const c = readJson(join(o.www, 'src', 'lib', 'changelog.json')).find((r) => r.version === version)?.changes ?? {};
	const points = (g) => `${g.title ? `### ${g.title}\n\n` : ''}${g.items.map((x) => `- ${x}`).join('\n')}\n`;
	const part = (title, list) => (list?.length ? `## ${title}\n\n${noteGroups(list).map(points).join('\n')}` : '');
	return [part('Что нового', c.ru), part('What is new', c.en), ORIGIN].filter(Boolean).join('\n');
}

function ensureRelease(o, version) {
	if (gh(['release', 'view', `v${version}`, '--json', 'tagName']).status === 0) return true;
	const made = gh(['release', 'create', `v${version}`, '--verify-tag', '--title', `BM Launcher ${version}`, '--notes', releaseNotes(o, version)]);
	if (made.status !== 0) console.log(`  ⚠ GitHub не создал релиз: ${made.stderr}`);
	return made.status === 0;
}

function uploaded(version, file, sha) {
	const r = gh(['release', 'view', `v${version}`, '--json', 'assets']);
	if (r.status !== 0) return false;
	return (JSON.parse(r.stdout || '{}').assets ?? []).some((a) => a.name === file && a.digest === `sha256:${sha}`);
}

async function putRelease(o, version, path, file) {
	if (!openCode(version) || !ensureRelease(o, version)) return null;
	const size = statSync(path).size;
	const sha = sha256(path);
	const ready = join(READY, file);
	mkdirSync(READY, { recursive: true });
	if (resolve(path) !== ready) copyFileSync(path, ready);
	for (let attempt = 1; attempt <= 3 && !uploaded(version, file, sha); attempt++) {
		const r = await live(`загружаю ${file} в релиз на GitHub (${mib(size)} МБ)`, ghBin(), ['release', 'upload', `v${version}`, ready, '--clobber', '-R', BUILD_REPO]);
		if (r.status !== 0) console.log(`  ⚠ Не загрузилось: ${r.stderr}`);
	}
	if (!uploaded(version, file, sha)) {
		console.log(`  ⚠ ${file} на GitHub не сошёлся с нашим файлом, не выкладываю.`);
		return null;
	}
	console.log(`  ✔ ${file} в релизе на GitHub, контрольная сумма сошлась`);
	return fileUrl(version, file);
}

function writeSize(o, file, size) {
	const path = join(o.www, SIZES);
	const kind = file.replace(/\d+\.\d+\.\d+/, '*');
	const kept = Object.entries(existsSync(path) ? readJson(path) : {}).filter(([n]) => n.replace(/\d+\.\d+\.\d+/, '*') !== kind);
	writeFileSync(path, JSON.stringify(Object.fromEntries([...kept, [file, size]]), null, '\t') + '\n');
}

const LINUX = [
	{ name: '.deb', artifact: 'linux-deb', ext: '.deb', file: (v) => `BM-Launcher-${v}_amd64.deb`, route: '/download/linux', key: 'linux', target: 'linux-x86_64-deb' },
	{ name: '.rpm', artifact: 'linux-rpm', ext: '.rpm', file: (v) => `BM-Launcher-${v}.x86_64.rpm`, route: '/download/linux-rpm', key: 'linux-rpm', target: 'linux-x86_64-rpm' },
	{ name: 'AppImage', artifact: 'linux-appimage', ext: '.AppImage', file: (v) => `BM-Launcher-${v}-x86_64.AppImage`, route: '/download/linux-appimage', key: 'linux-appimage', target: 'linux-x86_64-appimage' }
];
const LINUX_KEYS = LINUX.map((f) => f.key);
const SIZES = 'src/lib/release-files.json';

function signUpdate(o, path, version, name) {
	if (!existsSync(o.key)) {
		console.log(`  ⚠ Нет ключа ${o.key} — ${name} не подписан, автообновление для него в этот раз не включаю.`);
		return null;
	}
	const env = { ...process.env, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? '' };
	delete env.TAURI_SIGNING_PRIVATE_KEY;
	const tauriJs = join(ROOT, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');
	const r = spawnSync(process.execPath, [tauriJs, 'signer', 'sign', '-f', o.key, '--app-version', version, path], { cwd: ROOT, env, encoding: 'utf8' });
	if (r.status !== 0 || !existsSync(`${path}.sig`)) {
		console.log(`  ⚠ Не смог подписать ${name} — автообновление для него в этот раз не включаю.\n${r.stderr ?? ''}`);
		return null;
	}
	return readFileSync(`${path}.sig`, 'utf8').trim();
}

async function linuxRelease(o, version, siteDir, redirectsPath, build) {
	const id = build?.id();
	step('Жду Linux-версию с GitHub (сборка идёт около 5 минут)');
	if (!id) return console.log('  ⚠ GitHub так и не начал сборку Linux. Windows-версия уже вышла, Linux можно добрать позже.');
	console.log(`  Сборка: https://github.com/${BUILD_REPO}/actions/runs/${id}`);
	if (!(await watchRun(id)))
		return console.log('  ⚠ Linux-сборка упала. Windows-версия уже вышла, лог сборки — по ссылке выше.');
	const manifestPath = join(siteDir, 'manifest.json');
	const tmp = join(tmpdir(), `bm-linux-${process.pid}`);
	const m = readJson(manifestPath);
	if (m.version !== version) console.log(`  ⚠ В манифесте версия ${m.version}, а Linux-сборка — ${version}: автообновление на Linux не включаю.`);
	const done = [];
	for (const f of LINUX) {
		const got = await downloadArtifact(`скачиваю ${f.name} с GitHub`, id, f.artifact, tmp);
		if (got.status !== 0) {
			console.log(`  ⚠ Не смог скачать ${f.name} с GitHub за ${clock(got.ms)} — его пропускаю.\n${got.stderr}`);
			continue;
		}
		const gotBytes = dirBytes(tmp);
		console.log(`  ✔ ${f.name}: ${mib(gotBytes)} МБ за ${clock(got.ms)} (${mib(gotBytes / Math.max(1, got.ms / 1000))} МБ/с)`);
		const built = readdirSync(tmp).find((n) => n.endsWith(f.ext));
		if (!built) {
			console.log(`  ⚠ В сборке нет ${f.name} — его пропускаю.`);
			continue;
		}
		const file = f.file(version);
		const signature = signUpdate(o, join(tmp, built), version, f.name);
		const url = await putRelease(o, version, join(tmp, built), file);
		if (!url) continue;
		writeSize(o, file, statSync(join(tmp, built)).size);
		setRedirects(join(o.www, 'static', '_redirects'), [[f.route, url]]);
		m.downloads = { ...m.downloads, [f.key]: { file, url } };
		if (signature && m.version === version) m.platforms = { ...m.platforms, [f.target]: { url, signature } };
		done.push({ ...f, url });
	}
	rmSync(tmp, { recursive: true, force: true });
	if (!done.length) return console.log('  ⚠ Ни одного Linux-файла не выложил.');
	const siteStale = readdirSync(siteDir).filter((n) => /^BM-Launcher.*\.(deb|rpm|AppImage)$/.test(n));
	for (const n of siteStale) rmSync(join(siteDir, n));
	setRedirects(redirectsPath, SITE_REDIRECTS);
	writeFileSync(manifestPath, JSON.stringify(m, null, 2) + '\n');
	commit(o.www, `BM Launcher ${version} для Linux`, [SIZES, 'static/_redirects']);
	commit(o.site, `BM Launcher ${version} для Linux`, [
		'apps/web/public/launcher/manifest.json',
		'apps/web/public/_redirects',
		...siteStale.map((n) => `apps/web/public/launcher/${n}`)
	]);
	run('git', ['push', '-q'], { cwd: o.www });
	for (const f of done)
		if (!(await redirectsTo(f.route, f.url)))
			return console.log(`  Манифест с Linux-версией не пушу. Когда playbm.app оживёт: git -C "${o.site}" push`);
	run('git', ['push', '-q'], { cwd: o.site });
	for (const f of done) console.log(`  ✔ Linux ${f.name}: ${WWW_URL}${f.route}`);
}

const MAC = { dmg: (v) => `BM-Launcher-${v}-universal.dmg`, update: (v) => `BM-Launcher-${v}-universal.app.tar.gz`, route: '/download/mac' };

function openTag(version) {
	const list = gh(['api', `repos/${BUILD_REPO}/git/matching-refs/tags/v${version}`, '--jq', '.[].ref']);
	return list.status === 0 && list.stdout.split(/\s+/).includes(`refs/tags/v${version}`);
}

function openGit(...list) {
	const copy = resolve(process.env.BM_OPEN ?? join(ROOT, '../BMLauncher'));
	return spawnSync('git', list, { cwd: copy, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
}

function sendOpen(ref, version) {
	const git = openGit;
	const failed = (text) => {
		console.log(`  ⚠ Открытая копия не обновилась: ${text}`);
		return null;
	};
	const made = spawnSync(process.execPath, [join(ROOT, 'scripts/open.mjs'), ref], { cwd: ROOT, encoding: 'utf8' });
	if (made.status !== 0) return failed(made.stderr);
	const home = git('remote', 'get-url', 'origin').stdout?.trim() ?? '';
	if (!home.endsWith(`/${BUILD_REPO}.git`)) return failed(`папка открытой копии смотрит не на ${BUILD_REPO}`);
	if (git('add', '-A').status !== 0) return failed('git add не сработал');
	const sent = git('up', `BM Launcher ${version}`);
	if (sent.status !== 0) return failed(`${sent.stdout}\n${sent.stderr}`);
	return git('rev-parse', 'HEAD').stdout?.trim() || failed('не вижу последний коммит');
}

function openCode(version) {
	if (openTag(version)) return true;
	if (!sendOpen(`v${version}`, version)) return false;
	openGit('tag', '-f', `v${version}`);
	const tagged = openGit('push', '-q', 'origin', `refs/tags/v${version}`);
	if (tagged.status !== 0) console.log(`  ⚠ Тег открытой копии не ушёл: ${tagged.stderr}`);
	return tagged.status === 0;
}

function missingKeys() {
	const list = gh(['secret', 'list', '--json', 'name', '--jq', '.[].name']);
	if (list.status !== 0) return BUILD_KEYS;
	const known = list.stdout.split(/\s+/);
	return BUILD_KEYS.filter((name) => !known.includes(name));
}

function dispatchBuild(workflow, version) {
	return startBuild(workflow, () => openCode(version) && `v${version}`);
}

function startBuild(workflow, prepare) {
	const missing = missingKeys();
	if (missing.length) {
		console.log(`  ⚠ Не запускаю ${workflow}: в ${BUILD_REPO} нет ключей ${missing.join(', ')}. Положить: npm run build:keys`);
		return null;
	}
	const ref = prepare();
	if (!ref) return null;
	const before = builds(workflow);
	const r = gh(['workflow', 'run', workflow, '--ref', 'main', '-f', `ref=${ref}`]);
	if (r.status !== 0) {
		console.log(`  ⚠ GitHub не запустил сборку ${workflow}:\n${r.stderr}`);
		return null;
	}
	const told = /\/actions\/runs\/(\d+)/.exec(`${r.stdout}\n${r.stderr}`)?.[1];
	const find = () => (before && builds(workflow)?.find((id) => !before.includes(id))) || null;
	for (let i = 0; !told && i < 10; i++) {
		pause(6000);
		const id = find();
		if (id) return { id: () => id };
	}
	return { id: () => told ?? find() };
}

function builds(workflow) {
	const l = gh(['run', 'list', '--workflow', workflow, '--event', 'workflow_dispatch', '--json', 'databaseId', '--limit', '10']);
	return l.status === 0 ? JSON.parse(l.stdout || '[]').map((r) => String(r.databaseId)) : null;
}

async function windowsBuild(version) {
	step('Собираю установщик на GitHub из открытого кода');
	const id = startBuild('windows.yml', () => sendOpen('HEAD', version))?.id();
	if (!id) fail('GitHub не начал сборку Windows. Наружу ничего не вышло, запусти ту же команду ещё раз');
	const link = `https://github.com/${BUILD_REPO}/actions/runs/${id}`;
	console.log(`  Сборка: ${link}`);
	if (!(await watchRun(id, 'Windows'))) fail(`Сборка Windows упала: ${link}\n  Наружу ничего не вышло. После починки запусти ту же команду ещё раз`);
	const dir = join(ROOT, 'src-tauri', 'target', 'github');
	const got = await downloadArtifact('скачиваю установщик с GitHub', id, 'windows', dir);
	if (got.status !== 0) fail(`Не смог скачать установщик с GitHub: ${got.stderr}`);
	return dir;
}

async function macRelease(o, version, siteDir, build) {
	const id = build?.id();
	step('Жду Mac-версию с GitHub (сборка идёт около 15 минут)');
	if (!id) return console.log('  ⚠ GitHub так и не начал сборку для Mac. Остальные версии уже вышли.');
	console.log(`  Сборка: https://github.com/${BUILD_REPO}/actions/runs/${id}`);
	if (!(await watchRun(id, 'Mac'))) return console.log('  ⚠ Mac-сборка упала. Остальные версии уже вышли, лог сборки — по ссылке выше.');
	const tmp = join(tmpdir(), `bm-mac-${process.pid}`);
	rmSync(tmp, { recursive: true, force: true });
	const got = await downloadArtifact('скачиваю Mac-версию с GitHub', id, 'mac', tmp);
	if (got.status !== 0) return console.log(`  ⚠ Не смог скачать Mac-версию с GitHub — пропускаю.\n${got.stderr}`);
	const builtDmg = readdirSync(tmp).find((n) => n.endsWith('.dmg'));
	const builtUpd = readdirSync(tmp).find((n) => n.endsWith('.app.tar.gz'));
	if (!builtDmg) return console.log('  ⚠ В сборке нет .dmg — Mac пропускаю.');
	const manifestPath = join(siteDir, 'manifest.json');
	const m = readJson(manifestPath);
	const dmg = MAC.dmg(version);
	const dmgUrl = await putRelease(o, version, join(tmp, builtDmg), dmg);
	if (!dmgUrl) return rmSync(tmp, { recursive: true, force: true });
	writeSize(o, dmg, statSync(join(tmp, builtDmg)).size);
	let updUrl = null;
	let signature = null;
	if (builtUpd && m.version === version) {
		signature = signUpdate(o, join(tmp, builtUpd), version, 'Mac-обновление');
		if (signature) updUrl = await putRelease(o, version, join(tmp, builtUpd), MAC.update(version));
	} else if (m.version !== version) console.log(`  ⚠ В манифесте версия ${m.version}, а Mac-сборка — ${version}: автообновление на Mac не включаю.`);
	rmSync(tmp, { recursive: true, force: true });
	setRedirects(join(o.www, 'static', '_redirects'), [[MAC.route, dmgUrl]]);
	m.downloads = { ...m.downloads, mac: { file: dmg, url: dmgUrl } };
	if (updUrl && signature) m.platforms = { ...m.platforms, 'darwin-aarch64': { url: updUrl, signature }, 'darwin-x86_64': { url: updUrl, signature } };
	writeFileSync(manifestPath, JSON.stringify(m, null, 2) + '\n');
	commit(o.www, `BM Launcher ${version} для Mac`, [SIZES, 'static/_redirects']);
	commit(o.site, `BM Launcher ${version} для Mac`, ['apps/web/public/launcher/manifest.json']);
	run('git', ['push', '-q'], { cwd: o.www });
	if (!(await redirectsTo(MAC.route, dmgUrl)))
		return console.log(`  Манифест с Mac-версией не пушу. Когда playbm.app оживёт: git -C "${o.site}" push`);
	run('git', ['push', '-q'], { cwd: o.site });
	console.log(`  ✔ Mac: ${WWW_URL}${MAC.route}${updUrl ? ' · автообновление включено' : ''}`);
}

async function publish(o, version, file, siteDir, redirectsPath) {
	step('Пушу лаунчер с тегом и кладу установщик в релиз на GitHub');
	run('git', ['push', '-q', '--follow-tags']);
	const url = await putRelease(o, version, join(READY, file), file);
	if (!url) fail('Установщик не попал в релиз, манифест не трогаю. Повторить: npm run release -- --publish');
	if (existsSync(join(READY, SOLO.file)) && !(await putRelease(o, version, join(READY, SOLO.file), SOLO.file)))
		fail('Лаунчер без установки не попал в релиз, манифест не трогаю. Повторить: npm run release -- --publish');
	const linux = o.linux ? dispatchBuild('linux.yml', version) : null;
	const mac = o.mac ? dispatchBuild('mac.yml', version) : null;
	run('git', ['push', '-q'], { cwd: o.www });
	if (!(await redirectsTo('/download', url)))
		fail(`Манифест не пушу, чтобы лаунчеры не качали файл, которого ещё нет. Когда ${WWW_URL}/download заработает: npm run release -- --publish`);
	step('Пушу манифест на b0b0b0.dev');
	run('git', ['push', '-q'], { cwd: o.site });
	if (o.linux) await linuxRelease(o, version, siteDir, redirectsPath, linux);
	if (o.mac) await macRelease(o, version, siteDir, mac);
	console.log(`\n✔ Готово: ${version}. Скачать: ${WWW_URL}/download. Лаунчеры увидят обновление при следующем запуске.\n`);
	const dc = await sendRelease(version);
	console.log(dc.sent ? '✔ Сообщение в Discord отправлено\n' : `⚠ Discord: ${dc.reason}\n`);
	await vtAgain(o, version, join(READY, file), true);
}

function readJson(p) {
	return JSON.parse(readFileSync(p, 'utf8'));
}

function vtKey() {
	const fromEnv = process.env.VT_API_KEY?.trim();
	if (fromEnv) return fromEnv;
	const file = join(homedir(), '.virustotal-key');
	return existsSync(file) ? readFileSync(file, 'utf8').trim() || null : null;
}

async function vtUploadUrl(key, size) {
	const plain = 'https://www.virustotal.com/api/v3/files';
	if (size <= VT_PLAIN_LIMIT) return plain;
	const r = await fetch(`${plain}/upload_url`, { headers: { 'x-apikey': key } });
	if (!r.ok) throw new Error(`не дал адрес для большого файла: ${r.status}`);
	return (await r.json()).data;
}

async function virustotal(path) {
	const key = vtKey();
	if (!key) {
		console.log('  Пропускаю VirusTotal: нет ключа (переменная VT_API_KEY или файл ~/.virustotal-key)');
		return null;
	}
	const bytes = readFileSync(path);
	const sha = createHash('sha256').update(bytes).digest('hex');
	const form = new FormData();
	form.append('file', new Blob([bytes]), basename(path));
	try {
		const r = await fetch(await vtUploadUrl(key, bytes.length), { method: 'POST', headers: { 'x-apikey': key }, body: form });
		if (!r.ok && r.status !== 409) {
			console.log(`  VirusTotal не принял файл: ${r.status} ${(await r.text()).slice(0, 200)}`);
			return null;
		}
	} catch (e) {
		console.log(`  Не достучался до VirusTotal: ${e.message}`);
		return null;
	}
	const url = `https://www.virustotal.com/gui/file/${sha}`;
	console.log(`  VirusTotal: ${url}`);
	return url;
}

const VT_FRESH = 15 * 60_000;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function vtRescan(path) {
	const key = vtKey();
	if (!key) return null;
	const sha = vtLink(path).split('/').pop();
	try {
		const r = await fetch(`https://www.virustotal.com/api/v3/files/${sha}/analyse`, { method: 'POST', headers: { 'x-apikey': key } });
		if (r.ok || r.status === 409) return vtLink(path);
	} catch {}
	return virustotal(path);
}

function writeScan(www, version, url, scan) {
	const clean = scan && scan.bad === 0 ? { total: scan.total, date: new Date(scan.at).toISOString().slice(0, 10) } : undefined;
	writeKeepingEol(join(www, SCAN), JSON.stringify(url ? { version, url, clean } : null, null, '\t') + '\n');
}

function vtLink(path) {
	return `https://www.virustotal.com/gui/file/${createHash('sha256').update(readFileSync(path)).digest('hex')}`;
}

async function vtAgain(o, version, path, push) {
	step(`Смотрю итог VirusTotal для ${basename(path)}`);
	if (!vtKey()) return console.log('  Пропускаю: нет ключа VirusTotal');
	const url = vtLink(path);
	let scan = await vtScan(url, 15 * 60_000);
	if (scan?.bad && Date.now() - scan.at > VT_FRESH) {
		console.log('  Есть детекты, прошу проверить ещё раз. Жду до 15 минут, версия уже вышла, можно закрыть: Ctrl+C');
		const since = Date.now() - 60_000;
		const again = await vtRescan(path);
		scan = (again && (await vtScan(again, 15 * 60_000, since))) || scan;
	}
	if (!scan) return console.log('  ⚠ Итог VirusTotal не получил. Повторить: npm run release -- --virustotal');
	console.log(scan.names.length ? `  ⚠ Ругаются: ${scan.names.join(', ')}. Отчёт: ${url}` : '  ✔ Никто не ругается');
	writeScan(o.www, version, url, scan);
	if (commit(o.www, `Итог VirusTotal для ${version}`, [SCAN]) !== false && push) run('git', ['push', '-q'], { cwd: o.www });
	console.log(scan.bad ? '  На сайте только ссылка на отчёт, без числа' : `  ✔ На сайте: 0 из ${scan.total}`);
}

async function vtScan(url, waitMs = 5 * 60_000, since = 0) {
	const key = vtKey();
	const sha = url?.split('/').pop();
	if (!key || !sha) return null;
	const until = Date.now() + waitMs;
	for (;;) {
		try {
			const r = await fetch(`https://www.virustotal.com/api/v3/files/${sha}`, { headers: { 'x-apikey': key } });
			if (r.ok) {
				const a = (await r.json()).data?.attributes;
				const st = a?.last_analysis_stats;
				const total = st ? st.malicious + st.suspicious + st.undetected + st.harmless : 0;
				if (total > 0 && a.last_analysis_date * 1000 > since) {
					const names = Object.values(a.last_analysis_results ?? {}).filter((x) => ['malicious', 'suspicious'].includes(x.category)).map((x) => x.engine_name);
					const scan = { bad: st.malicious + st.suspicious, total, names, at: a.last_analysis_date * 1000 };
					console.log(`  VirusTotal: ${scan.bad} из ${scan.total}`);
					return scan;
				}
			}
		} catch {}
		if (Date.now() > until) {
			console.log('  VirusTotal ещё проверяет');
			return null;
		}
		await sleep(20_000);
	}
}

function changelogDate() {
	const d = new Date();
	return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

function writeKeepingEol(p, text) {
	const old = existsSync(p) ? readFileSync(p, 'utf8') : '';
	writeFileSync(p, old.includes('\r\n') ? text.replace(/\r?\n/g, '\r\n') : text);
}

function cmp(a, b) {
	const x = a.split('.').map(Number);
	const y = b.split('.').map(Number);
	for (let i = 0; i < 3; i++) if ((x[i] ?? 0) !== (y[i] ?? 0)) return (x[i] ?? 0) - (y[i] ?? 0);
	return 0;
}

function bumped(v, kind) {
	const [a, b, c] = v.split('.').map(Number);
	if (kind === 'major') return `${a + 1}.0.0`;
	if (kind === 'minor') return `${a}.${b + 1}.0`;
	return `${a}.${b}.${c + 1}`;
}

function ensureKey(o, confPath) {
	if (!existsSync(o.key)) {
		step(`Ключа подписи нет — создаю ${o.key}`);
		mkdirSync(dirname(o.key), { recursive: true });
		tauri(['signer', 'generate', '--ci', '-w', o.key]);
		console.log('\n  СОХРАНИ ЭТОТ КЛЮЧ В НАДЁЖНОЕ МЕСТО. Без него ни одно обновление больше не встанет у игроков.');
		console.log(`  Файлы: ${o.key} и ${o.key}.pub\n`);
	}
	if (!existsSync(`${o.key}.pub`)) fail(`Есть ключ ${o.key}, но нет ${o.key}.pub рядом`);
	const pub = readFileSync(`${o.key}.pub`, 'utf8').trim();
	const conf = readJson(confPath);
	if (conf.plugins?.updater?.pubkey !== pub) {
		step('Вписываю публичный ключ в tauri.conf.json');
		conf.plugins.updater.pubkey = pub;
		writeKeepingEol(confPath, JSON.stringify(conf, null, '\t') + '\n');
	}
}

function setVersion(version) {
	const conf = join(ROOT, 'src-tauri', 'tauri.conf.json');
	const c = readJson(conf);
	c.version = version;
	writeKeepingEol(conf, JSON.stringify(c, null, '\t') + '\n');

	const pkg = join(ROOT, 'package.json');
	const p = readJson(pkg);
	p.version = version;
	writeKeepingEol(pkg, JSON.stringify(p, null, '\t') + '\n');

	const cargo = join(ROOT, 'src-tauri', 'Cargo.toml');
	const t = readFileSync(cargo, 'utf8');
	const next = t.replace(/^(\[package\][\s\S]*?^version\s*=\s*)"[^"]*"/m, `$1"${version}"`);
	if (next === t && !t.includes(`version = "${version}"`)) fail('Не нашёл version в Cargo.toml');
	writeFileSync(cargo, next);

	const lock = join(ROOT, 'src-tauri', 'Cargo.lock');
	if (existsSync(lock)) {
		const l = readFileSync(lock, 'utf8');
		writeFileSync(lock, l.replace(/(name = "blau_launcher"\r?\nversion = )"[^"]*"/, `$1"${version}"`));
	}
}

function cleanSubject(s) {
	return s
		.replace(/\s*🐾\s*/gu, ' ')
		.replace(/\s*#\d+\s*$/u, '')
		.replace(/\s+/g, ' ')
		.trim();
}

function lastTag() {
	const r = spawnSync('git', ['describe', '--tags', '--abbrev=0', '--match', 'v[0-9]*'], { cwd: ROOT, encoding: 'utf8' });
	return r.status === 0 ? r.stdout.trim() : null;
}

function changesSince(commit) {
	if (!commit) return null;
	const log = out('git', [
		'log',
		'--first-parent',
		'--no-merges',
		'--format=%an%x09%s',
		`${commit}..HEAD`,
		'--',
		'.',
		':(exclude)docs',
		':(exclude)scripts',
		':(exclude).github',
		':(exclude)README.md',
		':(exclude)src-tauri/build.rs'
	]);
	return log
		.split('\n')
		.filter((line) => line && !/\[bot\]\t/u.test(line))
		.map((line) => cleanSubject(line.slice(line.indexOf('\t') + 1)))
		.filter((s) => s && !/^(Выпустил версию |Bump |Merge )/u.test(s));
}

function findInstaller(version, dir) {
	if (!existsSync(dir)) fail(`Нет папки ${dir} — сборка не положила установщик`);
	const exe = readdirSync(dir)
		.filter((f) => f.endsWith('-setup.exe') && f.includes(`_${version}_`))
		.map((f) => join(dir, f))
		.sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs)[0];
	if (!exe) fail(`Не нашёл установщик версии ${version} в ${dir}`);
	return exe;
}

function findSolo(dir) {
	const exe = o.local ? join(ROOT, 'src-tauri', 'target', 'release', 'BMLauncher.exe') : join(dir, SOLO.built);
	if (!existsSync(exe)) fail(`Нет файла без установки: ${exe}`);
	return exe;
}

const o = args();
const confPath = join(ROOT, 'src-tauri', 'tauri.conf.json');
const siteDir = join(o.site, 'apps', 'web', 'public', 'launcher');
const manifestPath = join(siteDir, 'manifest.json');
const bumpFiles = ['package.json', 'src-tauri/tauri.conf.json', 'src-tauri/Cargo.toml', 'src-tauri/Cargo.lock', WHATS_NEW].filter((f) =>
	existsSync(join(ROOT, f))
);

if (!existsSync(join(o.site, '.git'))) fail(`Не вижу репозиторий сайта в ${o.site} (поменяй через --site или BM_SITE)`);
if (!existsSync(join(o.www, '.git'))) fail(`Не вижу репозиторий playbm.app в ${o.www} (поменяй через --www или BM_WWW)`);

if (o.publish) {
	const built = readJson(manifestPath);
	const url = built.platforms?.['windows-x86_64']?.url ?? '';
	const builtFile = url.split('/').pop();
	if (!url.startsWith(`${RELEASES}/`) || !existsSync(join(READY, builtFile)))
		fail('Нечего выкладывать: сначала собери версию через npm run release');
	if (spawnSync('git', ['rev-parse', '-q', '--verify', `refs/tags/v${built.version}`], { cwd: ROOT }).status !== 0)
		fail(`Нет тега v${built.version} — версия собрана не до конца`);
	step(`Выкладываю ${built.version}`);
	await publish(o, built.version, builtFile, siteDir, join(o.site, 'apps', 'web', 'public', '_redirects'));
	process.exit(0);
}
if (o.linuxOnly) {
	const built = readJson(manifestPath);
	if (spawnSync('git', ['rev-parse', '-q', '--verify', `refs/tags/v${built.version}`], { cwd: ROOT }).status !== 0)
		fail(`Нет тега v${built.version} — сначала выпусти версию`);
	step(o.run ? `Беру готовую Linux-сборку ${o.run} для ${built.version}` : `Собираю ${built.version} для Linux`);
	await linuxRelease(o, built.version, siteDir, join(o.site, 'apps', 'web', 'public', '_redirects'), o.run ? { id: () => o.run } : dispatchBuild('linux.yml', built.version));
	process.exit(0);
}
if (o.macOnly) {
	const built = readJson(manifestPath);
	if (spawnSync('git', ['rev-parse', '-q', '--verify', `refs/tags/v${built.version}`], { cwd: ROOT }).status !== 0)
		fail(`Нет тега v${built.version} — сначала выпусти версию`);
	step(o.run ? `Беру готовую Mac-сборку ${o.run} для ${built.version}` : `Собираю ${built.version} для Mac`);
	await macRelease(o, built.version, siteDir, o.run ? { id: () => o.run } : dispatchBuild('mac.yml', built.version));
	process.exit(0);
}
if (o.virustotal) {
	const built = readJson(manifestPath);
	const builtFile = (built.platforms?.['windows-x86_64']?.url ?? '').split('/').pop();
	const exePath = join(READY, builtFile);
	if (!builtFile) fail('Не нашёл установщик последней версии');
	if (!existsSync(exePath)) run(ghBin(), ['release', 'download', `v${built.version}`, '-p', builtFile, '-D', READY, '-R', BUILD_REPO]);
	await vtAgain(o, built.version, exePath, o.push);
	process.exit(0);
}
if (!o.dirty && out('git', ['status', '--porcelain', '--', '.', ...[...bumpFiles, NOTES].map((f) => `:(exclude)${f}`)]))
	fail('В лаунчере есть незакоммиченные правки — сначала закоммить их (или --dirty)');

ensureKey(o, confPath);

let old = null;
try {
	old = readJson(manifestPath);
	if (!/^[A-Za-z0-9+/=]{40,}$/.test(old.platforms?.['windows-x86_64']?.signature ?? '')) old = null;
} catch {
	old = null;
}

const current = readJson(confPath).version;
const version = o.version ?? (old?.version && cmp(current, old.version) === 0 ? bumped(current, o.bump) : current);
if (old?.version && cmp(version, old.version) <= 0) {
	console.log(`\n  ⚠ ${version} не новее выпущенной ${old.version}: начинаю нумерацию заново.`);
	console.log(`    Лаунчеры с версией выше ${version} это обновление не увидят.`);
}

const since = lastTag();
const written = existsSync(join(ROOT, NOTES)) ? readJson(join(ROOT, NOTES)) : null;
const ru = changesSince(since);
const changes = written?.ru?.length
	? written
	: ru?.length
		? { ru }
		: since
			? { ru: ['Небольшие исправления и улучшения'], en: ['Small fixes and improvements'] }
			: { ru: ['Первая версия BM Launcher'], en: ['First release of BM Launcher'] };
const minimum = o.required || !old?.minimum || cmp(old.minimum, version) > 0 ? version : old.minimum;

step(`Выпускаю ${version}${o.required ? ' (обязательное)' : ''}, сейчас в коде ${current}${since ? `, изменения с ${since}` : ''}`);
for (const line of changes.ru) console.log(`  • ${line}`);
writeFileSync(join(ROOT, NOTES), JSON.stringify(changes, null, '\t') + '\n');

setVersion(version);
writeFileSync(join(ROOT, WHATS_NEW), JSON.stringify(changes, null, '\t') + '\n');

step('Коммичу версию в лаунчере');
const versionFiles = [...new Set([...bumpFiles, WHATS_NEW])];
run('git', [...QUIET, 'add', '-A', '--', ...versionFiles]);
if (out('git', ['status', '--porcelain', '--', ...versionFiles])) run('git', [...QUIET, 'commit', '-q', '-m', `Выпустил версию ${version}`, '--', ...versionFiles]);
else console.log(`  Версия ${version} уже закоммичена`);

let built = join(ROOT, 'src-tauri', 'target', 'release', 'bundle', 'nsis');
if (o.local) {
	step('Собираю установщик на этом компьютере');
	tauri(['build', '--bundles', 'nsis']);
} else built = await windowsBuild(version);

const exe = findInstaller(version, built);
const signature = signUpdate(o, exe, version, 'установщик Windows');
if (!signature) fail('Без подписи обновление у игроков не встанет, дальше не иду');
const soloExe = findSolo(built);
const soloSignature = signUpdate(o, soloExe, version, 'лаунчер без установки');
if (!soloSignature) fail('Без подписи лаунчер без установки не обновится, дальше не иду');

const file = `BM-Launcher-setup-${version}.exe`;
step(`Готовлю ${file} для релиза, а manifest.json — для b0b0b0.dev`);
const wwwFiles = join(o.www, 'static', 'files');
const wwwStale = existsSync(wwwFiles) ? readdirSync(wwwFiles).filter((f) => /^BM-Launcher.*\.(exe|deb|rpm)$/.test(f)) : [];
for (const f of wwwStale) rmSync(join(wwwFiles, f));
rmSync(READY, { recursive: true, force: true });
mkdirSync(READY, { recursive: true });
copyFileSync(exe, join(READY, file));
copyFileSync(soloExe, join(READY, SOLO.file));
writeSize(o, file, statSync(exe).size);
writeSize(o, SOLO.file, statSync(soloExe).size);
setRedirects(join(o.www, 'static', '_redirects'), [
	['/download', fileUrl(version, file)],
	[SOLO.route, fileUrl(version, SOLO.file)]
]);
const changelogPath = join(o.www, 'src', 'lib', 'changelog.json');
let changelog = [];
try {
	changelog = readJson(changelogPath);
} catch {}
step('Отдаю установщик на проверку VirusTotal');
const vt = await virustotal(exe);
await virustotal(soloExe);
writeScan(o.www, version, vt);
const entry = { version, date: changelogDate(), at: new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'), changes: { ...changes, orv: changes.ru } };
changelog = [entry, ...changelog.filter((r) => r.version !== version)].sort((a, b) => cmp(b.version, a.version));
writeKeepingEol(changelogPath, JSON.stringify(changelog, null, '\t') + '\n');
mkdirSync(siteDir, { recursive: true });
const oldUrl = old?.platforms?.['windows-x86_64']?.url ?? '';
const siteStale = readdirSync(siteDir).filter((f) => /^BM-Launcher-setup.*\.exe$/.test(f) && oldUrl !== `${SITE_URL}/${f}`);
for (const f of siteStale) rmSync(join(siteDir, f));
const redirectsPath = join(o.site, 'apps', 'web', 'public', '_redirects');
setRedirects(redirectsPath, SITE_REDIRECTS);
let linux = {};
try {
	const d = readJson(manifestPath).downloads ?? {};
	for (const k of [...LINUX_KEYS, 'mac']) if (d[k]) linux[k] = d[k];
} catch {}
const manifest = {
	version,
	minimum,
	pub_date: new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'),
	notes: changes.ru.join('\n'),
	changes: { ...changes, orv: changes.ru },
	platforms: {
		'windows-x86_64': { url: fileUrl(version, file), signature },
		[SOLO.target]: { url: fileUrl(version, SOLO.file), signature: soloSignature }
	},
	...(Object.keys(linux).length ? { downloads: linux } : {})
};
writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + '\n');

rmSync(join(ROOT, NOTES), { force: true });
run('git', ['tag', '-a', `v${version}`, '-m', `BM Launcher ${version}`]);

step('Коммичу ссылки на playbm.app и манифест на b0b0b0.dev');
commit(o.www, `BM Launcher ${version}`, [
	SIZES,
	'static/_redirects',
	'src/lib/changelog.json',
	SCAN,
	...wwwStale.map((f) => `static/files/${f}`)
]);
commit(o.site, `BM Launcher ${version}`, [
	'apps/web/public/launcher/manifest.json',
	'apps/web/public/_redirects',
	...siteStale.map((f) => `apps/web/public/launcher/${f}`)
]);

if (o.push) {
	await publish(o, version, file, siteDir, redirectsPath);
} else {
	console.log(`\n  Ничего не запушил. Установщик: ${exe}`);
	console.log('\n  Когда проверишь — выложи одной командой (сначала релиз на GitHub, потом сайт, манифест и Linux):');
	console.log('  npm run release -- --publish');
	console.log(`\n✔ ${version} собрана и закоммичена. Игроки увидят её только после --publish.\n`);
}
