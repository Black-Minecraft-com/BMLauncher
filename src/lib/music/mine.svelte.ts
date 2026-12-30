import { invoke } from '@tauri-apps/api/core';
import { MOST_SONGS, readSong, type Song } from './songs.ts';

const SONGS = 'bm-songs';

export type SongFile = { file: string; title: string };
export type Piece = { id: string; title: string; song: Song | null };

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
	#asked: Promise<void> | null = null;

	readonly pieces = $derived<readonly Piece[]>([
		...this.songs.map((song) => ({ id: song.id, title: song.name, song })),
		...this.files.map(({ file, title }) => ({ id: file, title, song: null }))
	]);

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

	async remove(piece: Piece) {
		if (piece.song) this.#write(this.songs.filter((s) => s.id !== piece.id));
		else {
			await invoke('songs_remove', { file: piece.id });
			this.files = this.files.filter((f) => f.file !== piece.id);
		}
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
