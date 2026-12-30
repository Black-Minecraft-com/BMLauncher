import type { DepNeed, NeedsLine } from '../doctorNeeds.ts';
import { needsAdvice } from '../doctorNeeds.ts';

export type CrashKind =
	| 'missingDependency'
	| 'outdatedDependency'
	| 'wrongVersion'
	| 'wrongLoader'
	| 'duplicateMod'
	| 'conflict'
	| 'modError'
	| 'corruptFile'
	| 'brokenConfig'
	| 'brokenWorld'
	| 'worldPack'
	| 'worldNeeds'
	| 'silentPack'
	| 'resourcePack'
	| 'outOfMemory'
	| 'tooMuchMemory'
	| 'systemMemory'
	| 'java'
	| 'javaTooNew'
	| 'badJava'
	| 'launchArgs'
	| 'graphics'
	| 'overlay'
	| 'shaders'
	| 'fileBusy'
	| 'noAccess'
	| 'diskFull'
	| 'antivirus'
	| 'sandbox'
	| 'serverVersion'
	| 'serverMods'
	| 'loginStale'
	| 'unknown';

export type StepAction =
	| 'installMissing'
	| 'fixJava'
	| 'moreMemory'
	| 'lessMemory'
	| 'withoutArgs'
	| 'replaceMod'
	| 'disableMod'
	| 'removeDuplicate'
	| 'resetConfig'
	| 'copyWorld'
	| 'disableShaders'
	| 'disablePack'
	| 'fixPack'
	| 'worldWithoutPack';

export type PackFlaw = 'big' | 'corrupt' | 'missing' | 'empty' | 'nested' | 'format' | 'compile';

export type DoctorStep = {
	action: StepAction;
	file: string | null;
	name: string | null;
	also: string[];
	version: string | null;
	mb: number | null;
};

export type CrashDiagnosis = {
	rowId: string;
	kind: CrashKind;
	sure: 'guess' | 'likely' | 'sure';
	others: number;
	locked: boolean;
	modFile: string | null;
	modName: string | null;
	projectId: string | null;
	dependencyId: string | null;
	dependencyName: string | null;
	modId: string | null;
	need: string | null;
	have: string | null;
	path: string | null;
	world: string | null;
	flaw: PackFlaw | null;
	java: number | null;
	javaSource: 'launcher' | 'computer' | 'chosen' | null;
	javaPath: string | null;
	needs: DepNeed[];
	steps: DoctorStep[];
	tried: number;
	refused: boolean;
	log: LogLine[];
};

export type LogLine = { text: string; hot: boolean };

export type Verdict = 'found' | 'clean' | 'same' | 'onlyInGame';

export type Checkup = { verdict: Verdict; diagnosis: CrashDiagnosis | null };

export type DoctorRecord = {
	at: number;
	times: number;
	kind: CrashKind;
	what: string;
	step: StepAction | null;
	byItself: boolean;
	outcome: 'helped' | 'again' | 'another' | null;
};

export type Line = { key: string; params?: Record<string, string> };

type Translate = (key: string, params?: Record<string, string>) => string;

const MB_IN_GB = 1024;

export function doctorNeeds(d: CrashDiagnosis, tr: Translate): NeedsLine | null {
	if (d.kind !== 'missingDependency' && d.kind !== 'outdatedDependency') return null;
	return needsAdvice(d.needs, d.modName ?? d.modId ?? null, tr);
}

export function doctorTitle(d: CrashDiagnosis, tr: Translate): string {
	return tr(doctorNeeds(d, tr)?.title ?? `doctor.${d.kind}.title`);
}

const FLAWS: Partial<Record<CrashKind, readonly PackFlaw[]>> = {
	shaders: ['missing', 'corrupt', 'empty', 'compile'],
	resourcePack: ['big', 'corrupt', 'empty', 'nested', 'format'],
	silentPack: ['corrupt', 'nested']
};

function flawTail(d: CrashDiagnosis): string {
	if (!d.path || !d.flaw || !FLAWS[d.kind]?.includes(d.flaw)) return 'text';
	const tail = `text${d.flaw[0].toUpperCase()}${d.flaw.slice(1)}`;
	return d.flaw === 'big' && d.sure === 'guess' ? `${tail}Guess` : tail;
}

function worldPackTail(d: CrashDiagnosis): string {
	if (!d.path) return 'text';
	if (!d.world) return 'textNoWorld';
	return d.steps.some((s) => s.action === 'worldWithoutPack') ? 'textTwin' : 'textStuck';
}

function mainLine(d: CrashDiagnosis, tr: Translate): Line[] {
	const mod = d.modName ?? d.modId ?? d.modFile ?? tr('doctor.someMod');
	const dep = d.dependencyName ?? d.dependencyId ?? tr('doctor.otherMod');
	const params = { mod, dep, file: d.path ?? d.modFile ?? mod, world: d.world ?? '', need: d.need ?? '', have: d.have ?? '', v: String(d.java ?? '') };
	const say = (tail: string): Line => ({ key: `doctor.${d.kind}.${tail}`, params });
	switch (d.kind) {
		case 'outdatedDependency':
			return [say(d.need ? 'textNeed' : 'text')];
		case 'wrongVersion': {
			const loader = !!d.dependencyId && d.dependencyId !== 'minecraft';
			const lines = [{ key: loader ? 'doctor.wrongVersion.textLoader' : 'doctor.wrongVersion.text', params: { mod, loader: dep } }];
			if (d.need) lines.push(say(d.have ? 'needHave' : 'need') as (typeof lines)[number]);
			return lines;
		}
		case 'corruptFile':
			return [say(d.modFile ? 'textShort' : 'text')];
		case 'java':
			return [say(d.java ? 'textVersion' : 'text')];
		case 'badJava':
			return [say(d.javaSource === 'computer' ? 'textComputer' : 'text')];
		case 'modError':
			return [say(d.sure === 'sure' ? 'textSure' : d.sure === 'guess' ? 'textGuess' : 'textLikely')];
		case 'conflict':
			return [say('text2')];
		case 'brokenWorld':
			return [say(!d.world ? 'textNoWorld' : d.sure === 'guess' ? 'textGuess' : 'text')];
		case 'worldPack':
			return [say(worldPackTail(d))];
		case 'worldNeeds':
			return [say(d.world ? 'text' : 'textNoWorld')];
		case 'shaders':
		case 'resourcePack':
		case 'silentPack':
			return [say(flawTail(d))];
		case 'serverVersion':
			return [say(d.need ? 'textNeed' : 'text')];
		case 'antivirus':
			return [say(d.modFile ? 'textFile' : 'text')];
		case 'unknown': {
			const suspect = d.steps.find((s) => s.action === 'disableMod');
			return suspect ? [{ key: 'doctor.unknown.textSuspect', params: { mod: suspect.name ?? suspect.file ?? mod } }] : [say('text')];
		}
		default:
			return [say('text')];
	}
}

export function doctorLines(d: CrashDiagnosis, tr: Translate): string[] {
	const needs = doctorNeeds(d, tr);
	const lines: Line[] = needs ? [{ key: needs.text, params: needs.params }] : mainLine(d, tr);
	const out = [lines.map((l) => tr(l.key, l.params)).join(' ')];
	const off = d.steps.find((s) => s.action === 'disableMod' && s.also.length > 0);
	if (off) out.push(tr('doctor.alsoOff', { mod: off.name ?? off.file ?? '', list: off.also.join(', ') }));
	if (d.others > 0) out.push(tr('doctor.others', { n: String(d.others) }));
	if (d.locked) out.push(tr('doctor.locked'));
	else if (d.tried > 0) out.push(tr(d.steps.length ? 'doctor.triedNext' : 'doctor.triedAll'));
	return out;
}

function inGb(mb: number | null): string {
	return String(Math.round(((mb ?? 0) / MB_IN_GB) * 10) / 10);
}

export function stepButton(d: CrashDiagnosis, s: DoctorStep, tr: Translate): string {
	const mod = s.name ?? s.file ?? tr('doctor.thisMod');
	switch (s.action) {
		case 'installMissing':
			return tr(doctorNeeds(d, tr)?.button ?? 'doctor.needs.fixInstall');
		case 'fixJava':
			return tr('doctor.step.fixJava');
		case 'withoutArgs':
			return tr('doctor.step.withoutArgs');
		case 'replaceMod':
			return d.kind === 'corruptFile' ? tr('common.redownload') : tr('doctor.step.replaceMod', { version: s.version ?? '' });
		default:
			return tr(`doctor.step.${s.action}`, { mod, gb: inGb(s.mb) });
	}
}

export function stepDone(d: CrashDiagnosis, s: DoctorStep, tr: Translate): string {
	const mod = s.name ?? s.file ?? tr('doctor.thisMod');
	switch (s.action) {
		case 'installMissing':
			return tr('doctor.needs.done');
		case 'fixJava':
			return tr('doctor.doneJava');
		case 'withoutArgs':
			return tr('doctor.doneArgs');
		case 'replaceMod':
			return tr('doctor.doneReinstall', { mod });
		default:
			return tr(`doctor.done.${s.action}`, { mod, gb: inGb(s.mb) });
	}
}

function inside(text: string): string {
	return text.charAt(0).toLowerCase() + text.slice(1);
}

export function stepPlan(d: CrashDiagnosis, s: DoctorStep, tr: Translate, now = false): string {
	return now ? `${stepButton(d, s, tr)}…` : tr('trouble.plan', { step: inside(stepButton(d, s, tr)) });
}

export function culpritOf(d: CrashDiagnosis): string | null {
	const needy = d.kind === 'missingDependency' || d.kind === 'outdatedDependency';
	return needy ? null : (d.modName ?? d.modFile);
}

export function alreadyDone(past: readonly DoctorRecord[], tr: Translate): string | null {
	const [last] = past;
	if (!last?.byItself || !last.step || last.outcome === 'helped') return null;
	return tr(last.outcome === 'another' ? 'trouble.alreadyAnother' : 'trouble.already', { step: inside(tr(`doctor.history.step.${last.step}`)) });
}

export function recordTitle(r: DoctorRecord, tr: Translate): string {
	const title = tr(`doctor.${r.kind}.title`);
	const named = r.what ? tr('doctor.history.line', { title, what: r.what }) : title;
	return r.times > 1 ? tr('doctor.history.times', { line: named, n: String(r.times) }) : named;
}

export function recordResult(r: DoctorRecord, tr: Translate): string {
	if (!r.step) return tr('doctor.history.nothing');
	const step = tr(`doctor.history.step.${r.step}`);
	if (r.step === 'copyWorld') return step;
	return tr('doctor.history.result', { step, result: tr(`doctor.history.${r.outcome ?? 'waiting'}`) });
}
