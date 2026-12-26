import { convertFileSrc } from '@tauri-apps/api/core';
import { invoke, isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { nextFile, readSaved, USUAL_DIM, type Saved, type TurnMinutes } from './backdrop.ts';

const KEY = 'ui-backdrop';

function stored(): string | null {
	try {
		return localStorage.getItem(KEY);
	} catch {
		return null;
	}
}

export function pictureUrl(file: string): string {
	return convertFileSrc(`_backdrop/${file}`, 'blau-img');
}

class Backdrop {
	files = $state.raw<string[]>([]);
	file = $state<string | null>(null);
	dim = $state(USUAL_DIM);
	turning = $state(false);
	minutes = $state<TurnMinutes>('5');
	busy = $state(false);
	#timer: ReturnType<typeof setInterval> | undefined;

	constructor() {
		const saved = readSaved(stored());
		this.file = saved.file;
		this.dim = saved.dim;
		this.turning = saved.turning;
		this.minutes = saved.minutes;
	}

	get url(): string | null {
		return this.file && isTauriAvailable() ? pictureUrl(this.file) : null;
	}

	async load() {
		if (!isTauriAvailable()) return;
		try {
			this.files = await invoke<string[]>('backdrop_list');
		} catch {
			return;
		}
		if (this.file && !this.files.includes(this.file)) this.choose(null);
		this.#restart();
	}

	async add(title: string) {
		if (this.busy) return;
		this.busy = true;
		try {
			const added = await invoke<string[]>('backdrop_add', { title });
			if (added.length === 0) return;
			this.files = [...this.files, ...added];
			this.choose(added[0]);
		} finally {
			this.busy = false;
		}
	}

	choose(file: string | null) {
		this.file = file;
		this.save();
		this.#restart();
	}

	async remove(file: string) {
		await invoke('backdrop_remove', { name: file });
		const next = nextFile(this.files, file);
		this.files = this.files.filter((f) => f !== file);
		if (this.file === file) this.choose(next === file ? null : next);
		else this.#restart();
	}

	turn(on: boolean) {
		this.turning = on;
		this.save();
		this.#restart();
	}

	every(minutes: TurnMinutes) {
		this.minutes = minutes;
		this.save();
		this.#restart();
	}

	save() {
		const saved: Saved = { file: this.file, dim: this.dim, turning: this.turning, minutes: this.minutes };
		try {
			localStorage.setItem(KEY, JSON.stringify(saved));
		} catch {
			return;
		}
	}

	#restart() {
		clearInterval(this.#timer);
		if (!this.turning || !this.file || this.files.length < 2) return;
		this.#timer = setInterval(() => {
			if (document.hidden) return;
			this.file = nextFile(this.files, this.file);
			this.save();
		}, Number(this.minutes) * 60_000);
	}
}

export const backdrop = new Backdrop();
