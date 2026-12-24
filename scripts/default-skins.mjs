import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { inflateRawSync } from 'node:zlib';

const MANIFEST = 'https://piston-meta.mojang.com/mc/game/version_manifest_v2.json';
const FOLDER = 'assets/minecraft/textures/entity/player/';
const SKIN = /^(wide|slim)\/[a-z]+\.png$/;
const OUT = resolve(dirname(fileURLToPath(import.meta.url)), '../static/skins');

async function get(url) {
	const reply = await fetch(url);
	if (!reply.ok) throw new Error(`${url}: ${reply.status}`);
	return reply;
}

function* entries(zip) {
	let end = zip.length - 22;
	while (end >= 0 && zip.readUInt32LE(end) !== 0x06054b50) end--;
	if (end < 0) throw new Error('Файл игры не похож на архив');
	let at = zip.readUInt32LE(end + 16);
	for (let left = zip.readUInt16LE(end + 10); left > 0; left--) {
		const [method, size] = [zip.readUInt16LE(at + 10), zip.readUInt32LE(at + 20)];
		const [name, extra, comment] = [zip.readUInt16LE(at + 28), zip.readUInt16LE(at + 30), zip.readUInt16LE(at + 32)];
		const local = zip.readUInt32LE(at + 42);
		yield {
			name: zip.toString('utf8', at + 46, at + 46 + name),
			read() {
				const from = local + 30 + zip.readUInt16LE(local + 26) + zip.readUInt16LE(local + 28);
				const packed = zip.subarray(from, from + size);
				return method === 0 ? packed : inflateRawSync(packed);
			}
		};
		at += 46 + name + extra + comment;
	}
}

const manifest = await (await get(MANIFEST)).json();
const version = await (await get(manifest.versions.find((entry) => entry.id === manifest.latest.release).url)).json();
const zip = Buffer.from(await (await get(version.downloads.client.url)).arrayBuffer());
let count = 0;
for (const entry of entries(zip)) {
	const path = entry.name.startsWith(FOLDER) ? entry.name.slice(FOLDER.length) : '';
	if (!SKIN.test(path)) continue;
	mkdirSync(dirname(join(OUT, path)), { recursive: true });
	writeFileSync(join(OUT, path), entry.read());
	count++;
}
if (!count) throw new Error(`В Minecraft ${version.id} нет папки ${FOLDER}`);
console.log(`✔ Стандартные скины из Minecraft ${version.id}: ${count}`);
