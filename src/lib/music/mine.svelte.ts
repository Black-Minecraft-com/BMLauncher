import { invoke } from '@tauri-apps/api/core';
import { readFavourites, readReady, readyTunes, sameTune, withTune, type Favourite } from './favourites.ts';
import { MOST_SONGS, readSong, type Song } from './songs.ts';
import type { Tune, TuneId } from './tunes.ts';

const SONGS = 'bm-songs';
const TUNES = 'bm-tunes';
const READY = 'bm-tunes-ready';

export type SongFile = { file: string; title: string };
export type Piece = { id: string; title: string; song: Song | null; liked: Favourite | null };

function saved(): Song[] {
	try {
		const list: unknown = JSON.parse(localStorage.getItem(SONGS) ?? '[]');
		return Array.isArray(list) ? list.map(readSong).filter((s): s is Song => !!s?.id) : [];
	} catch {
		return [];
	}
}

class Mine {
	songs = $state.raw<readonly Song[]>(saved());
	files = $state.raw<readonly SongFile[]>([]);
	tunes = $state.raw<readonly Favourite[]>(readFavourites(globalThis.localStorage?.getItem(TUNES) ?? null));
	ready = $state.raw<readonly TuneId[]>(readReady(globalThis.localStorage?.getItem(READY) ?? null));
	#asked: Promise<void> | null = null;

	readonly favourites = $derived<readonly Piece[]>([...readyTunes(this.ready), ...this.tunes].map((liked) => ({ id: liked.id, title: '', song: null, liked })));
	readonly own = $derived<readonly Piece[]>([
		...this.songs.map((song) => ({ id: song.id, title: song.name, song, liked: null })),
		...this.files.map(({ file, title }) => ({ id: file, title, song: null, liked: null }))
	]);
	readonly pieces = $derived<readonly Piece[]>([...this.favourites, ...this.own]);

	load(): Promise<void> {
		this.#asked ??= invoke<SongFile[]>('songs_list')
			.then((files) => void (this.files = files ?? []))
			.catch(() => void (this.#asked = null));
		return this.#asked;
	}

	async add(title: string) {
		this.files = (await invoke<SongFile[] | null>('songs_add', { title })) ?? this.files;
	}

	bytes(file: string): Promise<ArrayBuffer> {
		return invoke<ArrayBuffer>('songs_read', { file });
	}

	keep(song: Song): Song | null {
		const id = song.id || `song-${Date.now().toString(36)}`;
		const done = readSong(JSON.parse(JSON.stringify({ ...song, id })));
		if (!done) return null;
		const old = this.songs.some((s) => s.id === id);
		if (!old && this.songs.length >= MOST_SONGS) return null;
		return this.#write(old ? this.songs.map((s) => (s.id === id ? done : s)) : [...this.songs, done]) ? done : null;
	}

	liked(tune: Tune): Favourite | null {
		if (tune.id !== 'live') return readyTunes(this.ready).find((f) => f.tune.id === tune.id) ?? null;
		return this.tunes.find((f) => sameTune(f.tune, tune)) ?? null;
	}

	like(tune: Tune): boolean {
		if (tune.id !== 'live') return this.#keepReady([...this.ready.filter((id) => id !== tune.id), tune.id]);
		const next = withTune(this.tunes, tune);
		return !!next && this.#keepTunes(next);
	}

	unlike(tune: Tune) {
		if (tune.id !== 'live') return void this.#keepReady(this.ready.filter((id) => id !== tune.id));
		this.#keepTunes(this.tunes.filter((f) => !sameTune(f.tune, tune)));
	}

	async remove(piece: Piece) {
		if (piece.liked) this.unlike(piece.liked.tune);
		else if (piece.song) this.#write(this.songs.filter((s) => s.id !== piece.id));
		else {
			await invoke('songs_remove', { file: piece.id });
			this.files = this.files.filter((f) => f.file !== piece.id);
		}
	}

	#keepReady(ready: readonly TuneId[]): boolean {
		try {
			localStorage.setItem(READY, JSON.stringify(ready));
		} catch {
			return false;
		}
		this.ready = ready;
		return true;
	}

	#keepTunes(tunes: readonly Favourite[]): boolean {
		try {
			localStorage.setItem(TUNES, JSON.stringify(tunes));
		} catch {
			return false;
		}
		this.tunes = tunes;
		return true;
	}

	#write(songs: readonly Song[]): boolean {
		try {
			localStorage.setItem(SONGS, JSON.stringify(songs));
		} catch {
			return false;
		}
		this.songs = songs;
		return true;
	}
}

export const mine = new Mine();
