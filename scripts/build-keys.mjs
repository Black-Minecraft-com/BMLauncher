import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO = 'Black-Minecraft-com/BMLauncher';
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const read = (path) => (existsSync(path) ? readFileSync(path, 'utf8').replace(/^\uFEFF/, '') : '');
const cloud = Object.fromEntries(
	read(join(homedir(), '.tauri', 'bm-cloud.env'))
		.split(/\r?\n/)
		.filter((line) => line.includes('='))
		.map((line) => line.split(/=(.*)/s).slice(0, 2).map((part) => part.trim().replace(/^["']|["']$/g, '')))
);
const keys = { BM_CURSEFORGE_KEY: read(join(ROOT, 'src-tauri/secrets/curseforge.key')).trim() };
for (const name of ['BM_GOOGLE_CLIENT_ID', 'BM_GOOGLE_CLIENT_SECRET', 'BM_DROPBOX_CLIENT_ID', 'BM_YANDEX_CLIENT_ID']) keys[name] = cloud[name] ?? '';

let bad = 0;
for (const [name, value] of Object.entries(keys)) {
	const done = value && spawnSync('gh', ['secret', 'set', name, '-R', REPO], { input: value, encoding: 'utf8' });
	const ok = done && done.status === 0;
	if (!ok) bad++;
	console.log(ok ? `✔ ${name}` : `✖ ${name}: ${value ? done.stderr.trim() : 'нет на этом компьютере'}`);
}
console.log(bad ? '\nНе все ключи на месте' : `\n✔ Ключи лежат в секретах ${REPO}`);
process.exit(bad ? 1 : 0);
