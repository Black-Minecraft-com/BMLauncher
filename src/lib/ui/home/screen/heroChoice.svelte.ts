import { fromStore } from 'svelte/store';
import { page } from '$app/state';
import { activeWork } from '#lib/stores/activeWork.ts';
import { navigateApp } from '#lib/navigateApp.ts';
import type { InstanceListRowDto } from '#lib/packages/instances/index.ts';
import { library } from '../../library.svelte.ts';
import { logUi } from '../../uiLog.ts';
import { displayName } from '../describe.ts';
import type { HomePrefs } from './homePrefs.svelte.ts';
import { afterLaunch, mainBuild, type MainBuild } from './mainBuild.ts';

type Pick = { row: InstanceListRowDto | null; why: string };

const WHY: Record<keyof MainBuild, string> = {
	launching: 'она сейчас запускается',
	link: 'выбрана ссылкой',
	chosen: 'выбрана на главной',
	kept: 'игрок сам сделал её главной или запустил',
	last: 'в неё играли последней'
};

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
	#state = $derived.by((): MainBuild => ({
		launching: this.#launchingId,
		link: this.#rowParam,
		chosen: this.chosenRowId,
		kept: this.#prefs.value.selectedVersionId ?? null,
		last: library.lastPlayed?.rowId ?? null
	}));
	readonly pick = $derived.by((): Pick => {
		if (this.installingId) return { row: null, why: 'идёт установка' };
		const hit = mainBuild(this.#state, (rowId) => !!this.#byId(rowId));
		return hit ? { row: this.#byId(hit.rowId), why: WHY[hit.from] } : { row: null, why: 'нечего показать' };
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

	launched(rowId: string) {
		logUi(`Главная: запущена ${rowId}, ставлю её на большую карточку`);
		const next = afterLaunch(this.#state, rowId);
		if (this.#rowParam !== next.link) void navigateApp('/');
		this.chosenRowId = next.chosen;
		this.#prefs.value.selectedVersionId = next.kept;
		if (library.home) library.home.selectedVersionId = next.kept;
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
