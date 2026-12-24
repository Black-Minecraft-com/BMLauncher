import assert from 'node:assert/strict';
import { test } from 'node:test';
import { needsShaderMod, shaderAdvice } from './shaderHelp.ts';

test('Пиксель молчит, когда всё в порядке', () => {
	assert.equal(shaderAdvice({ hasPacks: true, state: 'fine', name: 'Iris' }, 'instance', false), null);
	assert.equal(shaderAdvice({ hasPacks: false, state: 'missing', name: 'Iris', projectId: 'x' }, 'instance', false), null);
	assert.equal(shaderAdvice({ hasPacks: false, state: 'fine', name: 'Iris' }, 'catalog', false), null);
});

test('Пиксель предлагает ровно то, чего не хватает', () => {
	const missing = shaderAdvice({ hasPacks: false, state: 'missing', name: 'Oculus', projectId: 'x' }, 'catalog', false);
	assert.deepEqual(missing, { text: 'shader.help.missing', button: 'shader.help.install', params: { mod: 'Oculus' } });
	assert.equal(shaderAdvice({ hasPacks: true, state: 'off', name: 'Iris', file: 'a' }, 'instance', false)?.button, 'shader.help.enable');
	assert.equal(shaderAdvice({ hasPacks: true, state: 'noLoader' }, 'instance', false)?.button, undefined);
	assert.equal(shaderAdvice({ hasPacks: true, state: 'fine', name: 'Iris' }, 'catalog', true)?.text, 'shader.help.ready');
});

test('шейдерам без Iris и OptiFine мод не нужен', () => {
	assert.equal(needsShaderMod([]), true);
	assert.equal(needsShaderMod(['iris', 'optifine']), true);
	assert.equal(needsShaderMod(['fabric']), true);
	assert.equal(needsShaderMod(['vanilla']), false);
});
