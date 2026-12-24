const NAME = 'bm-cosmetic-shots';
const STORE = 'shots';

type Row = { key: string; stamp: string; data: string };

let opened: Promise<IDBDatabase | null> | null = null;

function open(): Promise<IDBDatabase | null> {
	opened ??= new Promise((resolve) => {
		try {
			const request = indexedDB.open(NAME, 1);
			request.onupgradeneeded = () => {
				const store = request.result.createObjectStore(STORE, { keyPath: 'key' });
				store.createIndex('stamp', 'stamp');
			};
			request.onsuccess = () => resolve(request.result);
			request.onerror = () => resolve(null);
			request.onblocked = () => resolve(null);
		} catch {
			resolve(null);
		}
	});
	return opened;
}

function wrap<T>(request: IDBRequest<T>): Promise<T | undefined> {
	return new Promise((resolve) => {
		request.onsuccess = () => resolve(request.result);
		request.onerror = () => resolve(undefined);
	});
}

export async function cacheGet(key: string): Promise<string | null> {
	const db = await open();
	if (!db) return null;
	const row = await wrap<Row | undefined>(db.transaction(STORE).objectStore(STORE).get(key));
	return row?.data ?? null;
}

export async function cacheHas(key: string): Promise<boolean> {
	const db = await open();
	if (!db) return false;
	return (await wrap(db.transaction(STORE).objectStore(STORE).count(key))) === 1;
}

export async function cachePut(key: string, stamp: string, data: string): Promise<void> {
	const db = await open();
	if (!db) return;
	await wrap(db.transaction(STORE, 'readwrite').objectStore(STORE).put({ key, stamp, data } satisfies Row));
}

export async function cachePrune(stamp: string): Promise<void> {
	const db = await open();
	if (!db) return;
	const store = db.transaction(STORE, 'readwrite').objectStore(STORE);
	const cursor = store.index('stamp').openKeyCursor();
	cursor.onsuccess = () => {
		const at = cursor.result;
		if (!at) return;
		if (at.key !== stamp) store.delete(at.primaryKey);
		at.continue();
	};
}

export function fingerprint(text: string): string {
	let a = 0x811c9dc5;
	let b = 0x01000193 ^ text.length;
	for (let i = 0; i < text.length; i++) {
		const c = text.charCodeAt(i);
		a = Math.imul(a ^ c, 0x01000193);
		b = Math.imul(b + c, 0x85ebca6b) ^ (b >>> 13);
	}
	return (a >>> 0).toString(36) + (b >>> 0).toString(36);
}
