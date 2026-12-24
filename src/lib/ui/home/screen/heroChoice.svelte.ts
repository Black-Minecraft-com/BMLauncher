import { fromStore } from 'svelte/store';
import { page } from '$app/state';
import { activeWork } from '#lib/stores/activeWork.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import type { InstanceListRowDto } from '#lib/packages/instances/index.ts';
import { library } from '../../library.svelte.ts';
import { logUi } from '../../uiLog.ts';
import { displayName } from '../describe.ts';
import type { HomePrefs } from './homePrefs.svelte.ts';

type Pick = { row: InstanceListRowDto | null; why: string };

export class HeroChoice {
	installing = $state<string | null>(null);
	chosenRowId = $state<string | null>(null);
	#prefs: HomePrefs;
	#work = fromStore(activeWork);
	#rowParam = $derived(page.url.searchParams.get('row'));
	readonly installingId = $derived.by(() => {
		const work = this.#work.current;
		return this.installing ?? (work && 'installing' in work ? work.installing : null);
	});
	#launchingId = $derived.by(() => {
		const work = this.#work.current;
		return work && 'launching' in work ? work.launching : null;
	});
	readonly pick = $derived.by((): Pick => {
		if (this.installingId) return { row: null, why: 'идёт установка' };
		const picks: [InstanceListRowDto | null, string][] = [
			[this.#byId(this.#launchingId), 'она сейчас запускается'],
			[this.#byId(this.#rowParam), `выбрана ссылкой ?row=${this.#rowParam}`],
			[this.#byId(this.chosenRowId), 'выбрана на главной'],
			[this.#byId(this.#prefs.value.selectedVersionId), 'игрок сам сделал её главной'],
			[library.lastPlayed, 'в неё играли последней']
		];
		const hit = picks.find(([row]) => row);
		return hit ? { row: hit[0], why: hit[1] } : { row: null, why: 'нечего показать' };
	});
	readonly row = $derived(this.pick.row);
	readonly pendingVersion = $derived.by(() => {
		if (this.installingId) return this.installingId;
		const selected = this.#prefs.value.selectedVersionId;
		return !this.row && selected && !this.#prefs.installedIds.has(selected) ? selected : null;
	});

	constructor(prefs: HomePrefs) {
		this.#prefs = prefs;
	}

	followLink() {
		const row = this.#byId(this.#rowParam);
		if (row) this.keepAsMain(row, 'игрок нажал «Сделать главной»');
	}

	keepAsMain(row: InstanceListRowDto, why: string) {
		const prefs = this.#prefs;
		if (!prefs.ready || prefs.value.selectedVersionId === row.rowId) return;
		logUi(`Главная: большая карточка теперь «${displayName(row)}» (${row.rowId}), ${why}`);
		prefs.value.selectedVersionId = row.rowId;
		if (library.home) library.home.selectedVersionId = row.rowId;
		void prefs.save();
	}

	choose(rowId: string) {
		if (this.#rowParam) void navigateApp('/');
		this.chosenRowId = rowId;
		const row = this.#byId(rowId);
		if (row) this.keepAsMain(row, 'игрок выбрал её сам');
	}

	#byId(id: string | null): InstanceListRowDto | null {
		return id ? (library.rows.find((r) => r.rowId === id) ?? null) : null;
	}
}
