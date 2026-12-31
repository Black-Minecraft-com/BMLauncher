import { hiddenAccounts } from './accounts/hiddenAccounts.svelte.ts';
import { logUi } from './uiLog';

const KEY = 'streamer-mode';
const OPEN = '';
const CLOSE = '';
const TAGGED = new RegExp(`${OPEN}([^${CLOSE}]*)${CLOSE}`, 'g');

export type NickPart = { text: string; nick: boolean };

function readCached(): boolean {
	try {
		return localStorage.getItem(KEY) === 'on';
	} catch {
		return false;
	}
}

function paint(on: boolean) {
	if (typeof document !== 'undefined') document.documentElement.toggleAttribute('data-streamer', on);
}

export const streamer = $state({ on: readCached() });

paint(streamer.on);

export function applyStreamer(on: boolean, fromUser = false) {
	if (streamer.on === on) return;
	streamer.on = on;
	paint(on);
	try {
		if (on) localStorage.setItem(KEY, 'on');
		else localStorage.removeItem(KEY);
	} catch {
		void 0;
	}
	if (fromUser) logUi(`Режим стримера: ${on ? 'включён' : 'выключен'}`);
}

export function nickTag(name: string): string {
	return `${OPEN}${name}${CLOSE}`;
}

export function hasNick(text: string): boolean {
	return text.includes(OPEN);
}

export function nickParts(text: string): NickPart[] {
	const parts: NickPart[] = [];
	let last = 0;
	for (const m of text.matchAll(TAGGED)) {
		if (m.index > last) parts.push({ text: text.slice(last, m.index), nick: false });
		parts.push({ text: hiddenAccounts.shown(m[1]), nick: true });
		last = m.index + m[0].length;
	}
	if (last < text.length) parts.push({ text: text.slice(last), nick: false });
	return parts;
}

export function plainNicks(text: string): string {
	return text.replace(TAGGED, (_, name: string) => hiddenAccounts.shown(name));
}
