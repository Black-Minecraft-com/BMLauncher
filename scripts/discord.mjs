import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { noteGroups } from '../src/lib/ui/noteGroups.ts';

const WWW_URL = 'https://playbm.app';
const COLOR = 0xec7fab;
const DOWNLOAD_URL = `${WWW_URL}/#download`;
const HOOK_RE = /^https:\/\/(?:(?:ptb|canary)\.)?discord(?:app)?\.com\/api\/webhooks\/\d+\/[\w-]+\/?$/;
const PIXEL = [
	'Мяу! Обновляйся, пока я не запрыгнул на клавиатуру.',
	'Свежая версия уже ждёт. Я проверил лапой, всё работает!',
	'Новая версия на месте. Хвост трубой, играть можно!',
	'Я всё потрогал лапками: работает. Забирай обновление!',
	'Мур! Лаунчер стал лучше, а я так и остался пушистым.',
	'Обновление готово. Заслужил рыбку, но возьму ещё и лайк.'
];

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
const www = () => resolve(process.env.BM_WWW ?? 'E:/projects/playbm.app');
const hookFile = () => join(homedir(), '.tauri', 'discord-webhook.txt');
const sentFile = () => join(homedir(), '.tauri', 'discord-sent.json');

function hookUrls() {
	const raw = [process.env.BM_DISCORD_WEBHOOK ?? '', existsSync(hookFile()) ? readFileSync(hookFile(), 'utf8') : ''].join('\n');
	const all = [...new Set(raw.split(/[\s,]+/).filter(Boolean))];
	const urls = all.filter((u) => HOOK_RE.test(u));
	if (!all.length) return { urls, error: 'нет ссылки вебхука (файл discord-webhook.txt или BM_DISCORD_WEBHOOK)' };
	if (!urls.length) return { urls, error: 'ссылки вебхука не похожи на адреса Discord' };
	return { urls };
}

const hookId = (url) => createHash('sha256').update(url).digest('hex').slice(0, 12);

function readSent() {
	try {
		const v = JSON.parse(readFileSync(sentFile(), 'utf8'));
		return Array.isArray(v) ? v : [];
	} catch {
		return [];
	}
}

function markSent(version) {
	try {
		writeFileSync(sentFile(), JSON.stringify([...new Set([...readSent(), version])]));
	} catch {}
}

export function releaseData(version) {
	const log = JSON.parse(readFileSync(join(www(), 'src', 'lib', 'changelog.json'), 'utf8'));
	const rec = log.find((r) => r.version === version);
	if (!rec) throw new Error(`В changelog.json нет версии ${version}`);
	const lines = (rec.changes?.ru ?? []).map((s) => String(s).replace(/\s+/g, ' ').trim()).filter(Boolean);
	return { version, lines };
}

function clip(text, max) {
	if (text.length <= max) return text;
	const cut = text.slice(0, max);
	const sp = cut.lastIndexOf(' ');
	const base = (sp > max * 0.5 ? cut.slice(0, sp) : cut).replace(/(?:[\s,;:.\-–—(«"]|\s[а-яёa-z]{1,2})+$/i, '');
	return `${base}…`;
}

function headline(line, max) {
	if (line.length <= max) return line;
	const m = line.slice(0, max).match(/^(.{22,}?)(?:[:;—]| - )/);
	return m ? m[1].replace(/[\s,]+$/, '') : clip(line, max);
}

function esc(s) {
	return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

function pixelPhrase(version) {
	let h = 0;
	for (const c of version) h = (h * 31 + c.charCodeAt(0)) >>> 0;
	return PIXEL[h % PIXEL.length];
}

export function buildPayload({ version, lines }) {
	const shown = [];
	let used = 0;
	for (const l of lines.slice(0, 8)) {
		const line = clip(l, 300);
		if (used + line.length > 3000) break;
		shown.push(line);
		used += line.length;
	}
	const plain = (l) => l.replace(/([\\*_~`|>])/g, '\\$1');
	const list = noteGroups(shown)
		.map((g) => [g.title ? `**${plain(g.title)}**` : '', ...g.items.map((l) => `• ${plain(l)}`)].filter(Boolean).join('\n'))
		.join('\n\n');
	const rest = lines.length - shown.length;
	const text = [
		`# BM Launcher ${version}`,
		'Обновление лаунчера для Minecraft',
		list,
		rest > 0 ? `…и ещё ${rest}` : '',
		`*${pixelPhrase(version)}*`
	]
		.filter(Boolean)
		.join('\n\n');
	return {
		flags: 32768,
		allowed_mentions: { parse: [] },
		username: 'BM Launcher',
		avatar_url: `${WWW_URL}/pixel.png?v=2`,
		components: [
			{
				type: 17,
				accent_color: COLOR,
				components: [
					{ type: 10, content: text },
					{ type: 12, items: [{ media: { url: 'attachment://release.png' } }] },
					{ type: 14, divider: true, spacing: 1 },
					{ type: 1, components: [
						{ type: 2, style: 5, label: 'Скачать лаунчер', url: DOWNLOAD_URL },
						{ type: 2, style: 5, label: 'Что нового', url: `${WWW_URL}/updates` }
					] }
				]
			}
		],
		attachments: [{ id: 0, filename: 'release.png' }]
	};
}

function browserPath() {
	return [
		process.env.CHROME,
		'C:/Program Files/Google/Chrome/Application/chrome.exe',
		'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
		'/usr/bin/google-chrome',
		'/usr/bin/chromium',
		'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
	]
		.filter(Boolean)
		.find((b) => existsSync(b));
}

function page(data) {
	const groups = noteGroups(data.lines);
	const main = groups[0]?.title ? groups.map((g) => g.items[0]) : data.lines;
	const items = main.slice(0, 3).map((l) => headline(l, 92));
	let logo = '';
	const logoPath = join(www(), 'static', 'logo.png');
	if (existsSync(logoPath)) logo = `<img src="data:image/png;base64,${readFileSync(logoPath).toString('base64')}" alt="" />`;
	const catPath = join(www(), 'static', 'pixel-3d.png');
	const cat = existsSync(catPath) ? `<img class="cat" src="data:image/png;base64,${readFileSync(catPath).toString('base64')}" alt="" />` : '';
	const list = items.length
		? `<ul>${items.map((i) => `<li>${esc(i)}</li>`).join('')}</ul>`
		: '<p class="none">Небольшие улучшения и исправления</p>';
	return `<!doctype html><html lang="ru"><head><meta charset="utf-8" /><style>
html,body{margin:0;width:1200px;height:630px;overflow:hidden}
body{display:flex;align-items:center;background:#121317;color:#f5f5f7;font-family:'Segoe UI Variable Display','Segoe UI',system-ui,sans-serif}
.cat{width:400px;height:400px;margin:0 6px 0 14px;flex-shrink:0}
.main{width:720px}
.brand{display:flex;align-items:center;gap:14px;font-size:30px;font-weight:700;color:#a1a1a6}
.brand img{width:38px;height:38px}
.ver{font-size:150px;line-height:1.05;font-weight:800;letter-spacing:-.03em;color:#ec7fab;margin:6px 0 10px}
.tag{font-size:23px;color:#6e6e73;text-transform:uppercase;letter-spacing:.14em;margin-bottom:14px}
ul{margin:0;padding:0;list-style:none}
li{position:relative;padding-left:34px;margin-top:11px;font-size:29px;line-height:1.25;overflow-wrap:anywhere;color:#f5f5f7}
li:before{content:'';position:absolute;left:4px;top:.5em;width:12px;height:12px;border-radius:50%;background:#ec7fab}
.none{font-size:29px;color:#a1a1a6;margin:0}
.foot{position:absolute;right:56px;bottom:30px;font-size:22px;color:#6e6e73}
</style></head><body>${cat}<div class="main"><div class="brand">${logo}BM Launcher</div><div class="ver">${esc(data.version)}</div><div class="tag">Что нового</div>${list}</div><div class="foot">playbm.app</div></body></html>`;
}

export function renderImage(data, outFile) {
	const browser = browserPath();
	if (!browser) throw new Error('Нужен Chrome или Edge (или путь в переменной CHROME)');
	const dir = mkdtempSync(join(tmpdir(), 'bm-discord-'));
	try {
		const html = join(dir, 'release.html');
		writeFileSync(html, page(data));
		mkdirSync(dirname(outFile), { recursive: true });
		rmSync(outFile, { force: true });
		spawnSync(
			browser,
			['--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1', '--window-size=1200,630', `--user-data-dir=${join(dir, 'p')}`, `--screenshot=${outFile}`, pathToFileURL(html).href],
			{ stdio: 'ignore', timeout: 60000 }
		);
	} finally {
		rmSync(dir, { recursive: true, force: true });
	}
	if (!existsSync(outFile)) throw new Error('Не получилось нарисовать картинку');
	return outFile;
}

export function preview(version, outDir) {
	const data = releaseData(version);
	const png = renderImage(data, join(outDir, `release-${version}.png`));
	return { png, payload: buildPayload(data) };
}

export async function sendRelease(version, { force = false, fetchImpl = fetch } = {}) {
	try {
		const hooks = hookUrls();
		if (hooks.error) return { sent: false, reason: hooks.error };
		const keyOf = (u) => `${version}:${hookId(u)}`;
		const todo = force ? hooks.urls : hooks.urls.filter((u) => !readSent().includes(keyOf(u)));
		if (!todo.length) return { sent: false, reason: `сообщение о ${version} уже отправляли` };
		const data = releaseData(version);
		const dir = mkdtempSync(join(tmpdir(), 'bm-discord-'));
		let png;
		try {
			png = readFileSync(renderImage(data, join(dir, 'release.png')));
		} finally {
			rmSync(dir, { recursive: true, force: true });
		}
		const payload = JSON.stringify(buildPayload(data));
		let ok = 0;
		const fails = [];
		for (const [i, url] of todo.entries()) {
			try {
				const form = new FormData();
				form.append('payload_json', payload);
				form.append('files[0]', new Blob([png], { type: 'image/png' }), 'release.png');
				const res = await fetchImpl(`${url}?wait=true&with_components=true`, { method: 'POST', body: form, signal: AbortSignal.timeout(30000) });
				if (res.ok) {
					ok += 1;
					markSent(keyOf(url));
				} else fails.push(`вебхук ${i + 1}: Discord ответил ${res.status}`);
			} catch {
				fails.push(`вебхук ${i + 1}: нет сети или сбой отправки`);
			}
		}
		if (ok && !fails.length) return { sent: true, count: ok };
		return { sent: false, count: ok, reason: `отправлено ${ok} из ${todo.length}; ${fails.join('; ')}` };
	} catch {
		return { sent: false, reason: 'не получилось отправить (ошибка картинки или данных)' };
	}
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
	const [cmd, version, ...rest] = process.argv.slice(2);
	if (!['preview', 'send'].includes(cmd) || !/^\d+\.\d+\.\d+$/.test(version ?? '')) {
		console.error('Использование: node scripts/discord.mjs preview|send 1.4.1 [--force]');
		process.exit(1);
	}
	try {
		if (cmd === 'preview') {
			const { png, payload } = preview(version, join(root, '.discord-preview'));
			console.log(JSON.stringify(payload, null, 2));
			console.log(`Картинка: ${png}`);
		} else {
			const r = await sendRelease(version, { force: rest.includes('--force') });
			console.log(r.sent ? `✔ Сообщение о ${version} отправлено в Discord (каналов: ${r.count})` : `⚠ Не отправлено: ${r.reason}`);
			process.exit(r.sent ? 0 : 1);
		}
	} catch (e) {
		console.error(e.message);
		process.exit(1);
	}
}
