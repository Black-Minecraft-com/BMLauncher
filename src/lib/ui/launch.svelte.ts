import { t } from '#lib/i18n/index.svelte.ts';
import { isCancelled } from './home/describe';
import { createHomeScreen, type LaunchVanillaOutcomeDto } from '#lib/packages/home/index.ts';
import { InstancesFacade } from '#lib/packages/instances/index.ts';
import { downloads } from './downloads/downloads.svelte.ts';
import type { Job } from './downloads/types.ts';
import { errorText } from './home/describe';
import { logUi } from './uiLog';
import { invoke } from '#lib/packages/core-bridge/index.ts';
import { called } from './launchSeats.ts';
import { trouble } from './trouble/trouble.svelte.ts';
import { javaSwaps } from './javaSwap.svelte.ts';
import { hideLaunchNotice, showLaunchNotice } from './launchNoticeState.svelte';

type NeedsUpdate = Extract<LaunchVanillaOutcomeDto, { status: 'needsOfficialUpdate' }>;
type NeedsTrack = Extract<LaunchVanillaOutcomeDto, { status: 'needsTrackUpdate' }>;

export type TrackPrompt = Omit<NeedsTrack, 'status'> & {
	title?: string;
	start: () => Promise<LaunchVanillaOutcomeDto>;
};

export type MemoryPrompt = {
	freeMb: number;
	needMb: number;
	running: number;
	start: () => Promise<LaunchVanillaOutcomeDto>;
	fallbackBase: string;
	title?: string;
};

export type ArgsPrompt = {
	detail: string;
	start: () => Promise<LaunchVanillaOutcomeDto>;
	fallbackBase: string;
	title?: string;
};

export type JavaPrompt = {
	rowId: string;
	problem: 'missing' | 'broken' | 'bits32';
	path: string;
	start: () => Promise<LaunchVanillaOutcomeDto>;
	fallbackBase: string;
	title?: string;
};

export type CostumePrompt = {
	version: string;
	reason: 'install' | 'refresh' | 'unsupported' | 'failed';
	skin: boolean;
	start: () => Promise<LaunchVanillaOutcomeDto>;
	fallbackBase: string;
	title?: string;
};

export type GonePrompt = {
	rowId: string;
	names: string[];
	start: () => Promise<LaunchVanillaOutcomeDto>;
	fallbackBase: string;
	title?: string;
};

export type UpdatePrompt = {
	baseVersionId: string;
	remoteSha1: string;
	title?: string;
	start: () => Promise<LaunchVanillaOutcomeDto>;
};

export type LaunchNote = { text: string; bad: boolean };

const NOTE_VISIBLE_MS = 3500;

function promptFrom(o: NeedsUpdate, fallbackBase: string, start: UpdatePrompt['start']): UpdatePrompt {
	const raw = o as Record<string, unknown>;
	const pick = (a: unknown, b: unknown) => (typeof a === 'string' && a) || (typeof b === 'string' && b) || '';
	return {
		baseVersionId: pick(o.baseVersionId, raw.base_version_id) || fallbackBase,
		remoteSha1: pick(o.remoteSha1, raw.remote_sha1),
		start
	};
}

class Launches {
	list = $state.raw<readonly GameLauncher[]>([]);

	call(one: GameLauncher) {
		for (const other of this.list) if (other !== one && !other.busy) other.forget();
		this.list = called(this.list, one);
	}
}

export const launches = new Launches();

export class GameLauncher {
	busy = $state(false);
	updatePrompt = $state<UpdatePrompt | null>(null);
	trackPrompt = $state<TrackPrompt | null>(null);
	memoryPrompt = $state<MemoryPrompt | null>(null);
	javaPrompt = $state<JavaPrompt | null>(null);
	argsPrompt = $state<ArgsPrompt | null>(null);
	costumePrompt = $state<CostumePrompt | null>(null);
	gonePrompt = $state<GonePrompt | null>(null);
	backupNote = $state<string | null>(null);
	note = $state.raw<LaunchNote | null>(null);
	#since = $state(0);
	#seats = $state(0);
	#base = '';
	#extras: string[] = [];

	#rowId: string | null = null;
	private readonly screen = createHomeScreen();
	private readonly instances = new InstancesFacade();

	constructor(private readonly afterChange: () => Promise<void> = async () => {}) {}

	async run(start: () => Promise<LaunchVanillaOutcomeDto>, fallbackBase: string, title?: string, rowId?: string) {
		if (this.busy) return;
		this.#rowId = rowId ?? null;
		await this.#go(start, fallbackBase, title);
	}

	get job(): Job | null {
		return this.busy ? downloads.live((j) => j.kind === 'launch' && j.startedAt >= this.#since) : null;
	}

	get seated(): boolean {
		return this.#seats > 0;
	}

	get talking(): boolean {
		const asks = [this.updatePrompt, this.trackPrompt, this.memoryPrompt, this.javaPrompt, this.argsPrompt, this.costumePrompt, this.gonePrompt, this.backupNote, this.note];
		return this.busy || asks.some(Boolean);
	}

	seat(): () => void {
		this.#seats++;
		return () => void this.#seats--;
	}

	forget() {
		this.updatePrompt = null;
		this.trackPrompt = null;
		this.memoryPrompt = null;
		this.javaPrompt = null;
		this.argsPrompt = null;
		this.costumePrompt = null;
		this.gonePrompt = null;
		this.note = null;
	}

	async #go(start: () => Promise<LaunchVanillaOutcomeDto>, fallbackBase: string, title?: string) {
		if (this.busy) return;
		this.forget();
		launches.call(this);
		this.#since = Date.now();
		this.#extras = [];
		this.busy = true;
		hideLaunchNotice();
		javaSwaps.forget();
		this.say(title ? t('progress.preparingLaunchOf', { title }) : t('progress.preparingLaunch'));
		try {
			const outcome = await start();
			this.hush();
			if (outcome.status === 'needsOfficialUpdate') {
				this.updatePrompt = { ...promptFrom(outcome, fallbackBase, start), title };
				logUi(`Спрашиваю про обновление ${this.updatePrompt.baseVersionId} от Mojang для «${title ?? "?"}», кнопка «Играть» ждёт ответа`);
				return;
			}
			if (outcome.status === 'needsTrackUpdate') {
				const { status: _, ...offer } = outcome;
				this.trackPrompt = { ...offer, title, start };
				logUi(`Предлагаю перейти с ${offer.current} на ${offer.latest}, кнопка «Играть» ждёт ответа`);
				return;
			}
			if (outcome.status === 'lowMemory') {
				const { freeMb, needMb, running } = outcome;
				this.memoryPrompt = { freeMb, needMb, running, start, fallbackBase, title };
				logUi(`Мало памяти: свободно ${freeMb} МБ из нужных ${needMb}, запущено игр: ${running} — спрашиваю`);
				return;
			}
			if (outcome.status === 'badArgs') {
				this.argsPrompt = { detail: outcome.detail, start, fallbackBase, title };
				logUi(`Java не приняла параметры запуска (${outcome.detail}) — спрашиваю, запустить ли без них`);
				return;
			}
			if (outcome.status === 'goneMods') {
				const { rowId, names } = outcome;
				this.gonePrompt = { rowId, names, start, fallbackBase, title };
				logUi(`Из ${rowId} пропали моды (${names.join(', ')}) — спрашиваю, вернуть ли`);
				return;
			}
			if (outcome.status === 'costume') {
				const { version, reason, skin } = outcome;
				this.costumePrompt = { version, reason, skin, start, fallbackBase, title };
				logUi(`${skin ? 'Скин' : 'Костюм'} на ${version} (${reason}) — спрашиваю, кнопка «Играть» ждёт ответа`);
				return;
			}
			if (outcome.status === 'badJava') {
				const { rowId, problem, path } = outcome;
				this.javaPrompt = { rowId, problem, path, start, fallbackBase, title };
				logUi(`Выбранная Java не годится (${problem}, ${path}) — спрашиваю, пусть ли Пиксель подберёт сам`);
				return;
			}
			if (this.#rowId) trouble.launched(this.#rowId);
			showLaunchNotice(title, javaSwaps.take(this.#rowId));
			if (this.#extras.length) this.sayBriefly(t('progress.modsBack', { names: this.#extras.join(', ') }));
		} catch (e) {
			const msg = errorText(e);
			const cancelled = isCancelled(e);
			logUi(cancelled ? 'Запуск отменён' : `Запуск не удался: ${msg}`);
			this.hush();
			if (cancelled) this.sayBriefly(t('progress.launchCancelled'));
			else if (this.#rowId) await trouble.refused(this.#rowId, msg);
			else this.fail(t('progress.launchFailed', { error: msg }));
		} finally {
			this.busy = false;
		}
	}

	async answer(accept: boolean) {
		const prompt = this.updatePrompt;
		if (!prompt || this.busy) return;
		this.busy = true;
		logUi(`Ответ про обновление ${prompt.baseVersionId}: ${accept ? 'скачать свежую' : 'как есть'}`);
		this.#base = accept ? prompt.baseVersionId : '';
		this.say(accept ? t('progress.updating') : t('progress.launchingAsIs'));
		try {
			if (accept) await this.screen.applyOfficialVersionUpdate(prompt.baseVersionId);
			else await this.screen.declineOfficialVersionUpdate(prompt.baseVersionId, prompt.remoteSha1);
			await this.afterChange();
		} catch (e) {
			this.busy = false;
			logUi(`Ответ про обновление не сработал: ${errorText(e)}`);
			this.fail(t('common.failed', { error: errorText(e) }));
			return;
		}
		this.busy = false;
		await this.#go(prompt.start, prompt.baseVersionId);
	}

	async answerTrack(accept: boolean) {
		const prompt = this.trackPrompt;
		if (!prompt || this.busy) return;
		this.busy = true;
		this.backupNote = null;
		logUi(`Ответ про переход на ${prompt.latest}: ${accept ? 'перейти' : 'остаться на ' + prompt.current}`);
		this.say(
			accept
				? prompt.backupWorlds
					? t('track.progress.backup')
					: t('track.progress.switch', { version: prompt.latest })
				: t('progress.launchingAsIs')
		);
		try {
			if (accept) {
				const applied = await this.instances.applyTrack(prompt.rowId, prompt.latest);
				if (applied.backup) this.backupNote = applied.backup;
			} else {
				await this.instances.declineTrack(prompt.rowId, prompt.latest);
			}
			await this.afterChange();
		} catch (e) {
			this.busy = false;
			logUi(`Ответ про переход не сработал: ${errorText(e)}`);
			this.fail(t('common.failed', { error: errorText(e) }));
			return;
		}
		this.busy = false;
		await this.#go(prompt.start, accept ? prompt.latest : prompt.current, prompt.title);
	}

	async answerMemory(launch: boolean) {
		const prompt = this.memoryPrompt;
		if (!prompt || this.busy) return;
		this.memoryPrompt = null;
		logUi(`Ответ про память: ${launch ? 'всё равно запустить' : 'не сейчас'}`);
		if (!launch) return;
		try {
			await invoke('launcher_memory_confirm');
		} catch (e) {
			this.fail(t('common.failed', { error: errorText(e) }));
			return;
		}
		await this.#go(prompt.start, prompt.fallbackBase, prompt.title);
	}

	async answerArgs(launch: boolean) {
		const prompt = this.argsPrompt;
		if (!prompt || this.busy) return;
		this.argsPrompt = null;
		logUi(`Ответ про параметры запуска: ${launch ? 'запустить без них' : 'отмена'}`);
		if (!launch) return;
		try {
			await invoke('launch_tweaks_skip_once');
		} catch (e) {
			this.fail(t('common.failed', { error: errorText(e) }));
			return;
		}
		await this.#go(prompt.start, prompt.fallbackBase, prompt.title);
	}

	async answerJava(fix: boolean) {
		const prompt = this.javaPrompt;
		if (!prompt || this.busy) return;
		this.javaPrompt = null;
		logUi(`Ответ про Java: ${fix ? 'пусть Пиксель сам' : 'отмена'}`);
		if (!fix) return;
		try {
			await invoke('launcher_java_reset', { rowId: prompt.rowId });
		} catch (e) {
			this.fail(t('common.failed', { error: errorText(e) }));
			return;
		}
		await this.#go(prompt.start, prompt.fallbackBase, prompt.title);
	}

	async answerCostume(dress: boolean) {
		const prompt = this.costumePrompt;
		if (!prompt || this.busy) return;
		this.costumePrompt = null;
		const { version, reason } = prompt;
		const answer = dress ? 'dress' : reason === 'failed' ? 'once' : 'skip';
		logUi(`Ответ про костюм на ${version}: ${answer}`);
		try {
			await invoke('costume_answer', { version, reason, answer });
		} catch (e) {
			this.fail(t('common.failed', { error: errorText(e) }));
			return;
		}
		await this.#go(prompt.start, prompt.fallbackBase, prompt.title);
	}

	async answerGone(back: boolean) {
		const prompt = this.gonePrompt;
		if (!prompt || this.busy) return;
		this.gonePrompt = null;
		logUi(`Ответ про пропавшие моды в ${prompt.rowId}: ${back ? 'вернуть' : 'играть без них'}`);
		try {
			await invoke('gone_answer', { rowId: prompt.rowId, back });
		} catch (e) {
			this.fail(t('common.failed', { error: errorText(e) }));
			return;
		}
		await this.#go(prompt.start, prompt.fallbackBase, prompt.title);
	}

	dismissBackupNote() {
		this.backupNote = null;
	}

	say(text: string) {
		this.note = { text, bad: false };
	}

	fail(text: string) {
		launches.call(this);
		this.note = { text, bad: true };
	}

	sayBriefly(text: string) {
		const note = { text, bad: false };
		this.note = note;
		setTimeout(() => {
			if (this.note === note) this.hush();
		}, NOTE_VISIBLE_MS);
	}

	broughtBack(names: string[]) {
		this.#extras = names;
	}

	hush() {
		this.note = null;
	}

	async cancel() {
		await downloads.cancel(this.job ?? downloads.live((j) => j.kind === 'version' && j.title === this.#base));
	}
}

export async function onPlayStatsChanged(callback: () => void): Promise<() => void> {
	try {
		const { listen } = await import('@tauri-apps/api/event');
		return await listen('play-stats-changed', () => callback());
	} catch {
		return () => {};
	}
}
