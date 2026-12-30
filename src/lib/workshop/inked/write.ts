import type { TextKit } from './api.ts';
import { dyed, lettersOf, PALETTE, type Chunk, type Inked, type Style } from './ink.ts';

export type View = 'hash' | 'mini' | 'spigot' | 'codes';

const HEX_SINCE = 2566;
const LORE_SINCE = 1901;
const TWO_SIDED_SINCE = 3463;
const BARE_SINCE = 4325;
const SIGN_PARTS_SINCE = 5023;

export type Era = Pick<TextKit, 'format' | 'data' | 'sign'>;

export const knowsHex = (era: Era) => (era.data ?? 0) >= HEX_SINCE;
export const tintsLore = (era: Era) => (era.data ?? 0) >= LORE_SINCE;
export const namesItems = (era: Era) => era.format !== 'numeric';
const bareText = (era: Era) => (era.data ?? 0) >= BARE_SINCE;

const slashed = (text: string, quote: string) => quote + text.replaceAll('\\', '\\\\').replaceAll(quote, `\\${quote}`) + quote;

function component(era: Era, chunks: readonly Chunk[], styles: readonly Style[], upright = false): string {
	const key = (name: string) => (bareText(era) ? name : `"${name}"`);
	const color = (hex: string) => `"${knowsHex(era) ? hex : (PALETTE.find((p) => p.hex === hex)?.name ?? 'white')}"`;
	const looks = styles.map((s) => `,${key(s)}:true`).join('') + (upright && !styles.includes('italic') ? `,${key('italic')}:false` : '');
	const piece = ({ text, color: hex }: Chunk, more = '') => `{${key('text')}:${slashed(text, '"')},${key('color')}:${color(hex)}${more}}`;
	if (chunks.length === 1) return piece(chunks[0], looks);
	if (!chunks.length) return bareText(era) ? '""' : '{"text":""}';
	const head = looks ? `{${key('text')}:""${looks}}` : '""';
	return `[${[head, ...chunks.map((c) => piece(c))].join(',')}]`;
}

export const inkedTitle = (era: Era, chunks: readonly Chunk[], styles: readonly Style[]): string => component(era, chunks, styles);

const packed = (era: Era, text: string) => (bareText(era) ? text : slashed(text, era.data === null ? '"' : "'"));

export const inkedChat = (era: Era, chunks: readonly Chunk[], styles: readonly Style[]) => `/tellraw @a ${component(era, chunks, styles)}`;

export const inkedName = (era: Era, chunks: readonly Chunk[], styles: readonly Style[]): string => packed(era, component(era, chunks, styles, true));

export function inkedLore(era: Era, chunks: readonly Chunk[], styles: readonly Style[]): string {
	return (era.data ?? 0) >= LORE_SINCE ? inkedName(era, chunks, styles) : plainText(chunks);
}

export const plainText = (chunks: readonly Chunk[]): string => slashed(chunks.map((c) => c.text).join(''), '"');

export function inkedItem(era: Era, chunks: readonly Chunk[], styles: readonly Style[], item: string): string {
	const name = inkedName(era, chunks, styles);
	return era.format === 'components' ? `/give @p ${item}[custom_name=${name}]` : `/give @p ${item}{display:{Name:${name}}}`;
}

export const SIGN_LINES = 4;
export const SIGN_WIDE = 90;

export function inkedSign(era: Era, lines: readonly Chunk[][], styles: readonly Style[]): string {
	const four = Array.from({ length: SIGN_LINES }, (_, i) => packed(era, component(era, lines[i] ?? [], styles)));
	if ((era.data ?? 0) >= SIGN_PARTS_SINCE) return `/give @p ${era.sign}[waxed={},sign_text_front={messages:[${four.join(',')}]}]`;
	const words = (era.data ?? 0) >= TWO_SIDED_SINCE ? `is_waxed:1b,front_text:{messages:[${four.join(',')}]}` : four.map((line, i) => `Text${i + 1}:${line}`).join(',');
	if (era.format === 'components') return `/give @p ${era.sign}[block_entity_data={id:"minecraft:sign",${words}}]`;
	return `/give @p ${era.sign}${era.format === 'numeric' ? ' 1 0 ' : ''}{BlockEntityTag:{${words}}}`;
}

export const onServer = (command: string) => command.replace(/^\//, '/minecraft:');

const LETTER: Record<Style, string> = { bold: 'l', italic: 'o', underlined: 'n', strikethrough: 'm', obfuscated: 'k' };
const TAG: Record<Style, string> = { bold: 'b', italic: 'i', underlined: 'u', strikethrough: 'st', obfuscated: 'obf' };

const spaced = (hex: string, sign: string) => `${sign}x${[...hex.slice(1)].map((c) => sign + c).join('')}`;
const codeOf = (hex: string) => PALETTE.find((p) => p.hex === hex)?.code ?? 'f';

const INKS: Record<Exclude<View, 'mini'>, (hex: string, sign: string) => string> = {
	hash: (hex, sign) => `${sign}${hex}`,
	spigot: spaced,
	codes: (hex, sign) => sign + codeOf(hex)
};

const coded = (chunks: readonly Chunk[], styles: readonly Style[], view: Exclude<View, 'mini'>, sign: string) =>
	chunks.map(({ text, color }) => INKS[view](color, sign) + styles.map((s) => sign + LETTER[s]).join('') + text).join('');

function glued(units: readonly string[]): string[] {
	const out: string[] = [];
	for (const unit of units) {
		if (out.at(-1)?.endsWith('&')) out[out.length - 1] += unit;
		else out.push(unit);
	}
	return out;
}

const guarded = (text: string) => text.replace(/&(?=[0-9a-fk-orx]|#[0-9a-f]{6})/gi, '&&');

function mini({ text, stops, styles }: Inked): string {
	const safe = text.replace(/\\(?=[\\<]|$)/g, '\\\\').replaceAll('<', '\\<');
	const [open, close] = stops.length > 1 ? [`<gradient:${stops.join(':')}>`, '</gradient>'] : [`<${stops[0]}>`, `</${stops[0]}>`];
	const tags = styles.map((s) => TAG[s]);
	return tags.map((t) => `<${t}>`).join('') + open + safe + close + tags.toReversed().map((t) => `</${t}>`).join('');
}

export function inkedPlugin(design: Inked, view: View, step = 1): string {
	if (view === 'mini') return mini(design);
	const units = lettersOf(design.text);
	const parts = view === 'spigot' ? units : glued(units);
	const chunks = dyed(parts, design.stops, { step, sixteen: view === 'codes' });
	return coded(view === 'spigot' ? chunks : chunks.map((c) => ({ ...c, text: guarded(c.text) })), design.styles, view, '&');
}

export type Host = 'plain' | 'paper';

export function inkedMotd(rows: readonly (readonly Chunk[])[], styles: readonly Style[], host: Host): string {
	const safe = (chunks: readonly Chunk[]) =>
		coded(chunks, styles, host === 'paper' ? 'spigot' : 'codes', '\u00a7').replaceAll('\\', '\\\\').replace(/[^\x20-\x7e]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`);
	return `motd=${rows.map(safe).join('\\n')}`;
}

export const CHAT_MOST = 256;

export function fitted(write: (step: number) => string, letters: number, most = CHAT_MOST): { step: number; line: string } | null {
	for (let step = 1; step <= Math.max(1, letters); step++) {
		const line = write(step);
		if (line.length <= most) return { step, line };
	}
	return null;
}
