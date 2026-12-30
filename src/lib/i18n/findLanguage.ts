import { landFor, LOCALES, wordFor, type LocaleInfo } from './locales.ts';

const LATIN = "`qwertyuiop[]asdfghjkl;'zxcvbnm,.";
const LAYOUTS = ['ёйцукенгшщзхъфывапролджэячсмитьбю', "'йцукенгшщзхїфівапролджєячсмитьбю", 'ёйцукенгшўзх\'фывапролджэячсмітьбю'];
const AZERTY: [string, string] = ['azqwm', 'qwaz;'];
const QWERTZ: [string, string] = ['zy', 'yz'];
const CYRILLIC: Record<string, string> = {
	а: 'a', б: 'b', в: 'v', г: 'g', д: 'd', е: 'e', ж: 'zh', з: 'z', и: 'i', й: 'y', к: 'k', л: 'l', м: 'm', н: 'n', о: 'o', п: 'p', р: 'r', с: 's', т: 't', у: 'u',
	ф: 'f', х: 'h', ц: 'ts', ч: 'ch', ш: 'sh', щ: 'sch', ъ: '', ы: 'y', ь: '', э: 'e', ю: 'yu', я: 'ya', і: 'i', ї: 'yi', є: 'ye', ґ: 'g', ў: 'u'
};
const WORST = 9;

function swap(text: string, from: string, to: string): string {
	return [...text].map((c) => to[from.indexOf(c)] ?? c).join('');
}

function plain(text: string): string {
	return text
		.toLowerCase()
		.replaceAll('ё', 'е')
		.replace(/[a-zà-ỹ]/giu, (c) => c.normalize('NFD').replace(/\p{M}/gu, ''))
		.replaceAll('ø', 'o')
		.replaceAll('ł', 'l')
		.replace(/[^\p{L}\p{M}\p{N}]+/gu, ' ')
		.trim();
}

const latin = (text: string) => [...text].map((c) => CYRILLIC[c] ?? c).join('');

function mistakes(a: string, b: string): number {
	let before: number[] = [];
	let last = Array.from({ length: b.length + 1 }, (_, i) => i);
	for (let i = 1; i <= a.length; i++) {
		const row = [i];
		for (let j = 1; j <= b.length; j++) {
			row[j] = Math.min(last[j] + 1, row[j - 1] + 1, last[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
			if (i > 1 && j > 1 && a[i - 1] === b[j - 2] && a[i - 2] === b[j - 1]) row[j] = Math.min(row[j], before[j - 2] + 1);
		}
		before = last;
		last = row;
	}
	return last[b.length];
}

const forgiven = (length: number) => (length < 4 ? 0 : length < 6 ? 1 : length < 10 ? 2 : 3);

function distance(asked: string, name: string): number {
	if (name === asked) return 0;
	if (name.startsWith(asked)) return 1;
	const words = name.split(' ');
	if (words.some((word) => word.startsWith(asked))) return 1.2;
	if (asked.length >= 4 && name.includes(asked)) return 2;
	const most = forgiven(asked.length);
	if (!most) return WORST;
	let best = WORST;
	for (const word of words.length > 1 ? [name, ...words] : words) {
		for (const size of new Set([word.length, asked.length - 1, asked.length, asked.length + 1])) {
			if (size < 3 || size > word.length || Math.abs(size - asked.length) > most) continue;
			const wrong = mistakes(asked, word.slice(0, size));
			if (wrong <= most) best = Math.min(best, 3 + wrong + (size < word.length ? 0.5 : 0));
		}
	}
	return best;
}

let index: { lang: LocaleInfo; names: string[] }[] | null = null;

function names(): { lang: LocaleInfo; names: string[] }[] {
	return (index ??= LOCALES.map((lang) => {
		const all = [lang.name, lang.id, lang.intl, ...(lang.also?.split(' ') ?? [])];
		for (const reader of LOCALES) all.push(wordFor(lang, reader), landFor(lang, reader));
		const clean = all.map(plain).filter(Boolean);
		return { lang, names: [...new Set([...clean, ...clean.map(latin)])] };
	}));
}

function readings(typed: string): string[] {
	const raw = typed.toLowerCase();
	const out = [raw];
	for (const layout of LAYOUTS) out.push(swap(raw, LATIN, layout), swap(raw, layout, LATIN));
	for (const [from, to] of [AZERTY, QWERTZ]) out.push(swap(raw, from, to));
	return [...new Set(out.map(plain))].filter(Boolean);
}

export function findLanguages(typed: string): readonly LocaleInfo[] {
	if (!typed.trim()) return LOCALES;
	const [asked, ...others] = readings(typed);
	if (!asked) return [];
	const found = names()
		.map(({ lang, names: known }) => {
			let score = WORST;
			for (const name of known) {
				score = Math.min(score, distance(asked, name));
				for (const other of others) if (other.length > 1) score = Math.min(score, distance(other, name) + 0.6);
			}
			return { lang, score };
		})
		.filter((x) => x.score < WORST);
	const best = Math.min(...found.map((x) => x.score));
	return found
		.filter((x) => (best < 3 ? x.score < 3 : x.score <= best + 0.5))
		.sort((a, b) => a.score - b.score)
		.map((x) => x.lang);
}
