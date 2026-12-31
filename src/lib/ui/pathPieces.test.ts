import assert from 'node:assert/strict';
import { test } from 'node:test';
import { pathPieces } from './pathPieces.ts';

test('путь переносится после папки и не теряет ни буквы', () => {
	const windows = 'C:\\Program Files\\Java\\bin\\java.exe';
	assert.deepEqual(pathPieces(windows), ['C:\\', 'Program Files\\', 'Java\\', 'bin\\', 'java.exe']);
	assert.equal(pathPieces('/usr/lib/jvm/bin/java').join(''), '/usr/lib/jvm/bin/java');
	assert.deepEqual(pathPieces('Настройки'), ['Настройки']);
});
