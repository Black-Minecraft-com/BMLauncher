import { File as FileIcon, FileArchive, FileCode, FileText, Folder, Image, Package, ScrollText } from '@lucide/svelte';
import { extensionOf } from './filesFormat.ts';

const TEXT = new Set(['txt', 'md', 'cfg', 'conf', 'ini', 'properties', 'toml', 'yml', 'yaml', 'snbt']);
const CODE = new Set(['json', 'json5', 'js', 'mcmeta', 'nbt', 'dat']);
const IMAGE = new Set(['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp']);
const ARCHIVE = new Set(['zip', 'gz', 'rar', '7z', 'tar', 'mrpack']);

export function iconFor(entry: { name: string; isDir: boolean }) {
	if (entry.isDir) return Folder;
	const ext = extensionOf(entry.name);
	if (ext === 'jar') return Package;
	if (ext === 'log') return ScrollText;
	if (IMAGE.has(ext)) return Image;
	if (ARCHIVE.has(ext)) return FileArchive;
	if (CODE.has(ext)) return FileCode;
	if (TEXT.has(ext)) return FileText;
	return FileIcon;
}
