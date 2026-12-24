import assert from 'node:assert/strict';
import { test } from 'node:test';
import { needsAdvice, type DepNeed } from './doctorNeeds.ts';

const tr = (key: string, params: Record<string, string> = {}) =>
	`${key}(${Object.entries(params)
		.map(([k, v]) => `${k}=${v}`)
		.join(';')})`;

const emotecraft: DepNeed[] = [
	{ id: 'fabric-api', name: 'Fabric API', need: null, min: null, have: null, haveFile: null, by: ['Emotecraft', 'Player Animation Library'] },
	{
		id: 'player_animation_library',
		name: 'Player Animation Library',
		need: '>=1.3.0',
		min: '1.3.0',
		have: '1.2.10+mc.26.1',
		haveFile: 'PlayerAnimationLibMerged-1.2.10+mc.26.1.jar',
		by: ['Emotecraft']
	}
];

test('Emotecraft: Пиксель называет и Fabric API, и старую Player Animation Library', () => {
	const advice = needsAdvice(emotecraft, 'Emotecraft', tr);
	assert.ok(advice);
	assert.equal(advice.title, 'doctor.needs.title');
	assert.equal(advice.text, 'doctor.needs.text');
	assert.equal(advice.button, 'doctor.needs.fixBoth');
	assert.equal(advice.params.mod, 'Emotecraft');
	assert.equal(
		advice.params.list,
		'Fabric API, doctor.needs.update(dep=Player Animation Library;need=1.3.0;have=1.2.10)'
	);
});

test('одна недостающая зависимость — просто «поставить»', () => {
	const advice = needsAdvice([emotecraft[0]], null, tr);
	assert.equal(advice?.title, 'doctor.missingDependency.title');
	assert.equal(advice?.button, 'doctor.needs.fixInstall');
	assert.equal(advice?.params.mod, 'Emotecraft');
});

test('без списка Пиксель говорит по-старому', () => {
	assert.equal(needsAdvice([], 'X', tr), null);
	assert.equal(needsAdvice(undefined, 'X', tr), null);
});
