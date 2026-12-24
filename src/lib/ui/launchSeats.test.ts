import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { called, homeless } from './launchSeats.ts';

const SRC = new URL('../../', import.meta.url).pathname.replace(/^\/(\w:)/, '$1');

const files = (dir: string): string[] =>
	readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(join(dir, e.name)) : /\.(ts|svelte)$/.test(e.name) && !e.name.includes('.test.') ? [join(dir, e.name)] : []));

test('вопрос без места на странице достаётся окну лаунчера', () => {
	const page = { name: 'page', seated: true, talking: true };
	const left = { name: 'left', seated: false, talking: true };
	const calm = { name: 'calm', seated: false, talking: false };
	assert.deepEqual(homeless([page, left, calm]), [left]);
});

test('последний запуск стоит последним и не двоится', () => {
	assert.deepEqual(called(called(called([], 'a'), 'b'), 'a'), ['b', 'a']);
});

test('игра запускается только через GameLauncher, иначе её вопрос никто не покажет', () => {
	const strays = files(SRC).filter((path) => {
		const code = readFileSync(path, 'utf8');
		return /launchRow\(|instances_launch_row'/.test(code) && !/[lL]auncher\.run\(/.test(code) && !path.includes('InstancesFacade');
	});
	assert.deepEqual(strays, []);
});

test('окно лаунчера показывает вопросы без места', () => {
	assert.match(readFileSync(join(SRC, 'routes/+layout.svelte'), 'utf8'), /<LaunchAsks \/>/);
});
