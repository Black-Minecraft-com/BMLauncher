import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchWords, shownInCrate } from './launchStage.ts';

const stage = (key: string) => ({ message: '', key });

test('скачивание при запуске видно только в ящике', () => {
	assert.equal(shownInCrate({ visible: true, stage: stage('progress.librariesBytes') }), true);
	assert.equal(shownInCrate({ visible: true, stage: stage('progress.assets') }), true);
});

test('проверка файлов и сам запуск остаются внизу', () => {
	assert.equal(shownInCrate({ visible: false, stage: stage('progress.libraries') }), false);
	assert.equal(shownInCrate({ visible: true, stage: stage('progress.starting') }), false);
	assert.equal(shownInCrate({ visible: true, stage: null }), false);
});

test('при запуске по шагам видно проверку, пропажу мода и его возвращение', () => {
	const gone = (name: string) => ({ message: '', key: 'progress.missingMods', params: { name } });
	assert.equal(launchWords({ stage: stage('progress.libraries'), extras: [] }).key, 'progress.preparingLaunch');
	assert.deepEqual(launchWords({ stage: gone('А'), extras: [] }), { key: 'progress.modGone', params: { name: 'А' } });
	assert.deepEqual(launchWords({ stage: gone('А'), extras: ['А'] }), { key: 'progress.modsBack', params: { names: 'А' } });
	assert.deepEqual(launchWords({ stage: gone('Б'), extras: ['А'] }), { key: 'progress.modGone', params: { name: 'Б' } });
	assert.deepEqual(launchWords({ stage: stage('progress.starting'), extras: ['А', 'Б'] }), { key: 'progress.modsBack', params: { names: 'А, Б' } });
	assert.equal(launchWords({ stage: stage('progress.starting'), extras: [] }).key, 'progress.starting');
});
