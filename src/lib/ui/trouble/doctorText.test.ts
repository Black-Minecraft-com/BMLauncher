import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import {
	doctorLines,
	doctorTitle,
	recordResult,
	recordTitle,
	alreadyDone,
	stepButton,
	stepPlan,
	stepDone,
	type CrashDiagnosis,
	type CrashKind,
	type DoctorRecord,
	type DoctorStep,
	type PackFlaw,
	type StepAction
} from './doctorText.ts';

const KINDS: CrashKind[] = [
	'missingDependency', 'outdatedDependency', 'wrongVersion', 'wrongLoader', 'duplicateMod', 'conflict', 'modError',
	'corruptFile', 'brokenConfig', 'brokenWorld', 'worldPack', 'worldNeeds', 'silentPack', 'resourcePack', 'outOfMemory', 'tooMuchMemory', 'systemMemory', 'java', 'javaTooNew',
	'badJava', 'launchArgs', 'graphics', 'overlay', 'shaders', 'fileBusy', 'noAccess', 'diskFull', 'antivirus', 'sandbox',
	'serverVersion', 'serverMods', 'loginStale', 'unknown'
];
const ACTIONS: StepAction[] = [
	'installMissing', 'fixJava', 'moreMemory', 'lessMemory', 'withoutArgs', 'replaceMod', 'disableMod', 'removeDuplicate',
	'resetConfig', 'copyWorld', 'disableShaders', 'disablePack', 'fixPack', 'worldWithoutPack'
];

const FLAWS: PackFlaw[] = ['big', 'corrupt', 'missing', 'empty', 'nested', 'format', 'compile'];

const step = (action: StepAction): DoctorStep => ({ action, file: 'a.jar', name: 'Lamps', also: ['Extra'], version: '2.0', mb: 6144 });

const blank: CrashDiagnosis = {
	rowId: 'row', kind: 'unknown', sure: 'likely', others: 0, locked: false, modFile: null, modName: null, projectId: null,
	dependencyId: null, dependencyName: null, modId: null, need: null, have: null, path: null, world: null, flaw: null, java: null,
	javaSource: null, javaPath: null, needs: [], steps: [], tried: 0, refused: false, log: []
};

const full: Partial<CrashDiagnosis> = {
	others: 2, tried: 1, modFile: 'a.jar', modName: 'Lamps', dependencyId: 'glow', need: '2.0', have: '1.0', world: 'Дом', java: 21,
	javaSource: 'computer', steps: [step('disableMod')]
};

for (const lang of ['ru', 'en']) {
	const dict: Record<string, string> = JSON.parse(readFileSync(new URL(`../../i18n/messages/${lang}.json`, import.meta.url), 'utf8'));
	const tr = (key: string, params: Record<string, string> = {}) => {
		assert.ok(key in dict, `${lang}: нет ключа ${key}`);
		return dict[key].replace(/\{(\w+)\}/g, (_, name: string) => {
			assert.ok(name in params, `${lang}: ${key} ждёт ${name}`);
			return params[name];
		});
	};

	test(`${lang}: у каждой поломки есть слова`, () => {
		for (const kind of KINDS) {
			for (const sure of ['guess', 'likely', 'sure'] as const) {
				const packs = FLAWS.map((flaw) => ({ flaw, path: 'Pack.zip', world: 'Дом' }));
				const twin = { path: 'Pack.zip', world: 'Дом', steps: [step('worldWithoutPack')] };
				for (const extra of [{}, full, { locked: true }, { tried: 2 }, { path: 'Pack.zip' }, twin, ...packs]) {
					const d = { ...blank, ...extra, kind, sure };
					assert.ok(doctorTitle(d, tr));
					assert.ok(doctorLines(d, tr).every(Boolean));
				}
			}
		}
	});

	test(`${lang}: у каждого шага есть кнопка, итог и строка в истории`, () => {
		for (const action of ACTIONS) {
			assert.ok(stepButton(blank, step(action), tr));
			assert.ok(stepDone(blank, step(action), tr));
			assert.ok(stepPlan(blank, step(action), tr) && stepPlan(blank, step(action), tr, true));
			for (const outcome of ['helped', 'again', 'another', null] as const) {
				const r: DoctorRecord = { at: 1, times: 2, kind: 'modError', what: 'Lamps', step: action, byItself: false, outcome };
				assert.ok(recordTitle(r, tr) && recordResult(r, tr));
				const said = alreadyDone([{ ...r, byItself: true }], tr);
				assert.equal(!!said, outcome !== 'helped');
				assert.equal(alreadyDone([r], tr), null);
			}
		}
	});
}
