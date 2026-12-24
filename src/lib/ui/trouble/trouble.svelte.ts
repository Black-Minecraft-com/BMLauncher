import { t } from '#lib/i18n/index.svelte.ts';
import { isTauriAvailable } from '#lib/packages/core-bridge/index.ts';
import { downloads } from '../downloads/downloads.svelte.ts';
import { errorText } from '../home/describe.ts';
import { logUi } from '../uiLog.ts';
import { crashDoctor } from './crashDoctor.ts';
import { stepDone, type CrashDiagnosis, type DoctorStep, type Verdict } from './doctorText.ts';
import { arrive, change, close, forget, installTrouble, NO_TROUBLES, rowTrouble, shownTrouble, troubleOf, type Trouble } from './troubleBook.ts';

type Mending = { diagnosis: CrashDiagnosis; step: DoctorStep };

class TroubleDesk {
	#book = $state.raw(NO_TROUBLES);
	#busy = $state<string | null>(null);
	#started = false;
	mended = $state(0);
	readonly shown = $derived(shownTrouble(this.#book));
	readonly job = $derived.by(() => {
		const rowId = this.shown?.rowId;
		return rowId && this.locked ? downloads.live((j) => j.rowId === rowId) : null;
	});
	readonly locked = $derived(!!this.shown && (this.#busy === this.shown.key || !!this.shown.mending));

	of(rowId: string): Trouble | null {
		return troubleOf(this.#book, rowId);
	}

	start() {
		if (this.#started || !isTauriAvailable()) return;
		this.#started = true;
		void this.#listen();
	}

	async #listen() {
		const { listen } = await import('@tauri-apps/api/event');
		await listen<CrashDiagnosis>('game-crashed', (e) => this.#crashed(e.payload));
		await listen<Mending>('doctor-mending', ({ payload: { diagnosis, step } }) => {
			logUi(`Окно поломки: «${diagnosis.rowId}», Пиксель чинит сам (${step.action})`);
			this.#arrive(rowTrouble(diagnosis.rowId, { diagnosis, mending: step }));
		});
		await listen<string>('doctor-mended', (e) => this.launched(e.payload));
		for (const d of await crashDoctor.troubles()) if (!this.of(d.rowId)) this.#crashed(d);
	}

	#arrive(one: Trouble) {
		const now = this.shown;
		this.#book = arrive(this.#book, one, this.#busy ?? (now?.mending ? now.key : null));
	}

	#crashed(diagnosis: CrashDiagnosis) {
		logUi(`Окно поломки: «${diagnosis.rowId}», ${diagnosis.kind}`);
		this.#arrive(rowTrouble(diagnosis.rowId, { diagnosis }));
	}

	open(rowId: string) {
		const one = this.of(rowId);
		if (one) this.#arrive(one);
	}

	close() {
		if (!this.locked) this.#book = close(this.#book);
	}

	launched(rowId: string) {
		const one = this.of(rowId);
		if (one) this.#book = forget(this.#book, one.key);
	}

	async refused(rowId: string, why: string) {
		const diagnosis = (await crashDoctor.troubles()).find((d) => d.rowId === rowId && d.refused) ?? null;
		logUi(`Окно поломки: «${rowId}» не запустилась, ${why}`);
		this.#arrive(rowTrouble(rowId, { diagnosis, refusal: why }));
	}

	installFailed(why: string, retry: (() => void) | null = null) {
		logUi(`Окно поломки: установка не удалась, ${why}`);
		this.#arrive(installTrouble(why, retry));
	}

	async take(one: Trouble, step: DoctorStep): Promise<string | null> {
		const { rowId, diagnosis } = one;
		if (this.#busy || !rowId || !diagnosis) return null;
		this.#busy = one.key;
		try {
			await crashDoctor.take(rowId, step);
			const steps = diagnosis.steps.filter((s) => s.action !== step.action);
			const parts = step.action === 'copyWorld' ? { diagnosis: { ...diagnosis, steps } } : {};
			this.#book = change(this.#book, one.key, { ...parts, done: stepDone(diagnosis, step, t) });
			this.mended++;
			return null;
		} catch (e) {
			return t('common.failed', { error: errorText(e) });
		} finally {
			this.#busy = null;
		}
	}

	async checkup(one: Trouble): Promise<Verdict> {
		const { verdict, diagnosis } = await crashDoctor.checkup(one.rowId ?? '');
		const parts = verdict === 'clean' ? { done: t('trouble.check.clean') } : { diagnosis, refusal: null };
		this.#book = change(this.#book, one.key, parts);
		return verdict;
	}

	cancel() {
		return downloads.cancel(this.job);
	}
}

export const trouble = new TroubleDesk();
