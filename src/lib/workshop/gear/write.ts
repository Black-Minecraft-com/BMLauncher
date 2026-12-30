import type { Format } from '../banners/api.ts';
import { dyed, flatText, lettersOf, rowsOf, type Inked } from '../inked/ink.ts';
import { inkedLore, inkedName, knowsHex, plainText, tintsLore } from '../inked/write.ts';
import type { GearKit } from './api.ts';
import { BOOK, stacks, type Piece } from './design.ts';

type Era = { format: Format; data: number | null; sign: string };
export type Numbers = ReadonlyMap<string, number | null>;

const CHEST_CELLS = 27;

const eraOf = (kit: Pick<GearKit, 'format' | 'data'>): Era => ({ format: kit.format, data: kit.data, sign: '' });
export const colorsNames = (kit: Pick<GearKit, 'format'>) => kit.format !== 'numeric';
export const colorsLore = (kit: Pick<GearKit, 'format' | 'data'>) => tintsLore(eraOf(kit));

export const unitsOf = (text: Inked): string[] => rowsOf(text.text).flatMap(lettersOf);

function chunksOf(era: Era, text: Inked, step: number, row: string, from: number) {
	return dyed(lettersOf(row), text.stops, { step, sixteen: !knowsHex(era) }, from, unitsOf(text).length);
}

function nameOf(era: Era, text: Inked, step: number): string {
	const chunks = chunksOf(era, text, step, flatText(text.text), 0);
	return era.format === 'numeric' ? plainText(chunks) : inkedName(era, chunks, text.styles);
}

function loreOf(era: Era, text: Inked, step: number): string {
	let from = 0;
	const rows = rowsOf(text.text).map((row) => {
		const chunks = chunksOf(era, text, step, row, from);
		from += lettersOf(row).length;
		return inkedLore(era, chunks, text.styles);
	});
	return `[${rows.join(',')}]`;
}

const inked = (list: readonly string[], open: string, close: string) => (list.length ? open + list.join(',') + close : '');

function parts(kit: GearKit, piece: Piece, step: number, inside: boolean): string[] {
	const era = eraOf(kit);
	const is = inside ? ':' : '=';
	const charms = Object.entries(piece.charms).map(([id, level]) => `${id}:${level}`);
	const out: string[] = [];
	if (charms.length) out.push(`${piece.id === BOOK ? 'stored_enchantments' : 'enchantments'}${is}{${charms.join(',')}}`);
	if (piece.trim) out.push(`trim${is}{pattern:${piece.trim.pattern},material:${piece.trim.material}}`);
	if (piece.dye) out.push(`dyed_color${is}${parseInt(piece.dye.slice(1), 16)}`);
	if (piece.forever) out.push(`unbreakable${is}{}`);
	if (piece.name) out.push(`custom_name${is}${nameOf(era, piece.name, step)}`);
	if (piece.lore) out.push(`lore${is}${loreOf(era, piece.lore, step)}`);
	return out;
}

function tag(kit: GearKit, piece: Piece, step: number): string {
	const era = eraOf(kit);
	const numeric = kit.format === 'numeric';
	const numbers = new Map(kit.charms.map((c) => [c.id, c.number]));
	const charms = Object.entries(piece.charms).flatMap(([id, level]) => (numeric ? (numbers.get(id) == null ? [] : [`{id:${numbers.get(id)},lvl:${level}}`]) : [`{id:${id},lvl:${level}}`]));
	const looks = [...(piece.dye ? [`color:${parseInt(piece.dye.slice(1), 16)}`] : []), ...(piece.name ? [`Name:${nameOf(era, piece.name, step)}`] : []), ...(piece.lore ? [`Lore:${loreOf(era, piece.lore, step)}`] : [])];
	const list = [
		inked(charms, `${piece.id === BOOK ? 'StoredEnchantments' : numeric ? 'ench' : 'Enchantments'}:[`, ']'),
		piece.trim ? `Trim:{pattern:"minecraft:${piece.trim.pattern}",material:"minecraft:${piece.trim.material}"}` : '',
		inked(looks, 'display:{', '}'),
		piece.forever ? 'Unbreakable:1b' : ''
	].filter(Boolean);
	return inked(list, '{', '}');
}

export const gearItem = (kit: GearKit, piece: Piece): string => piece.id + (kit.format === 'components' ? inked(parts(kit, piece, 1, false), '[', ']') : tag(kit, piece, 1));

export function gearCommand(kit: GearKit, piece: Piece, step = 1): string {
	const count = piece.count > 1 ? ` ${piece.count}` : '';
	if (kit.format === 'components') return `/give @p ${piece.id}${inked(parts(kit, piece, step, false), '[', ']')}${count}`;
	const body = tag(kit, piece, step);
	if (kit.format === 'tag') return `/give @p ${piece.id}${body}${count}`;
	return `/give @p ${piece.id}${body ? ` ${piece.count} 0 ${body}` : count}`;
}

export const cellsOf = (pieces: readonly Piece[]): Piece[] => pieces.flatMap((p) => (stacks(p.id) ? [p] : Array.from({ length: p.count }, () => ({ ...p, count: 1 }))));

export function chestCommand(kit: GearKit, pieces: readonly Piece[], step = 1): string | null {
	const cells = cellsOf(pieces);
	if (!cells.length || cells.length > CHEST_CELLS) return null;
	if (kit.format === 'components') {
		const items = cells.map((p, slot) => `{slot:${slot},item:{id:${p.id},count:${p.count}${inked(parts(kit, p, step, true), ',components:{', '}')}}}`);
		return `/give @p chest[container=[${items.join(',')}]]`;
	}
	const items = cells.map((p, slot) => {
		const body = tag(kit, p, step);
		return `{Slot:${slot}b,id:"minecraft:${p.id}",Count:${p.count}b${body && `,tag:${body}`}}`;
	});
	return `/give @p chest${kit.format === 'numeric' ? ' 1 0 ' : ''}{BlockEntityTag:{Items:[${items.join(',')}]}}`;
}
