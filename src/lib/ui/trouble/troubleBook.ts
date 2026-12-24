import type { CrashDiagnosis, DoctorStep } from './doctorText.ts';

export type Trouble = {
	key: string;
	rowId: string | null;
	diagnosis: CrashDiagnosis | null;
	refusal: string | null;
	install: string | null;
	retry: (() => void) | null;
	mending: DoctorStep | null;
	done: string | null;
};

export type TroubleBook = { list: readonly Trouble[]; shown: string | null };

export const INSTALL_KEY = 'install';

export const NO_TROUBLES: TroubleBook = { list: [], shown: null };

const BLANK: Omit<Trouble, 'key' | 'rowId'> = { diagnosis: null, refusal: null, install: null, retry: null, mending: null, done: null };

export function rowTrouble(rowId: string, parts: Partial<Trouble>): Trouble {
	return { ...BLANK, ...parts, key: `row:${rowId}`, rowId };
}

export function installTrouble(install: string, retry: (() => void) | null): Trouble {
	return { ...BLANK, key: INSTALL_KEY, rowId: null, install, retry };
}

export function troubleOf(book: TroubleBook, rowId: string): Trouble | null {
	return book.list.find((t) => t.rowId === rowId) ?? null;
}

export function shownTrouble(book: TroubleBook): Trouble | null {
	return book.list.find((t) => t.key === book.shown) ?? null;
}

function put(list: readonly Trouble[], one: Trouble): readonly Trouble[] {
	return list.some((t) => t.key === one.key) ? list.map((t) => (t.key === one.key ? one : t)) : [...list, one];
}

export function arrive(book: TroubleBook, one: Trouble, busyWith: string | null): TroubleBook {
	const waits = busyWith !== null && busyWith !== one.key && book.shown === busyWith;
	return { list: put(book.list, one), shown: waits ? book.shown : one.key };
}

export function change(book: TroubleBook, key: string, parts: Partial<Trouble>): TroubleBook {
	return { ...book, list: book.list.map((t) => (t.key === key ? { ...t, ...parts } : t)) };
}

export function forget(book: TroubleBook, key: string): TroubleBook {
	return { list: book.list.filter((t) => t.key !== key), shown: book.shown === key ? null : book.shown };
}

export function close(book: TroubleBook): TroubleBook {
	const now = shownTrouble(book);
	if (!now) return { ...book, shown: null };
	return now.done || !now.rowId ? forget(book, now.key) : { ...book, shown: null };
}
