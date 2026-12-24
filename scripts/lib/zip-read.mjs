import { inflateRawSync } from 'node:zlib';

const END = 0x06054b50;
const CENTRAL = 0x02014b50;
const LOCAL = 0x04034b50;

export function readZip(data) {
	let end = data.length - 22;
	while (end >= 0 && data.readUInt32LE(end) !== END) end--;
	if (end < 0) throw new Error('не zip-архив');
	const count = data.readUInt16LE(end + 10);
	let at = data.readUInt32LE(end + 16);
	const entries = new Map();
	for (let i = 0; i < count; i++) {
		if (data.readUInt32LE(at) !== CENTRAL) throw new Error('битый zip: нет записи каталога');
		const nameLength = data.readUInt16LE(at + 28);
		const extraLength = data.readUInt16LE(at + 30);
		const commentLength = data.readUInt16LE(at + 32);
		entries.set(data.toString('utf8', at + 46, at + 46 + nameLength), {
			method: data.readUInt16LE(at + 10),
			size: data.readUInt32LE(at + 20),
			offset: data.readUInt32LE(at + 42)
		});
		at += 46 + nameLength + extraLength + commentLength;
	}
	return {
		read(name) {
			const entry = entries.get(name);
			if (!entry) throw new Error(`в установщике нет ${name}`);
			if (data.readUInt32LE(entry.offset) !== LOCAL) throw new Error('битый zip: нет локальной записи');
			const start = entry.offset + 30 + data.readUInt16LE(entry.offset + 26) + data.readUInt16LE(entry.offset + 28);
			const raw = data.subarray(start, start + entry.size);
			if (entry.method === 0) return raw;
			if (entry.method === 8) return inflateRawSync(raw);
			throw new Error(`zip-метод ${entry.method} не поддержан`);
		}
	};
}
