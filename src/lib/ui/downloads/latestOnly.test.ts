import assert from 'node:assert/strict';
import { test } from 'node:test';
import { latestOnly, type JobKind } from './types.ts';

const job = (id: number, kind: JobKind, rowId: string | null, title: string) => ({ id, kind, rowId, title });

test('один и тот же мод, скачанный дважды, в списке один раз', () => {
	const jobs = [job(3, 'mod', 'a', 'Sodium'), job(2, 'mod', 'b', 'Sodium'), job(1, 'mod', 'a', 'Sodium')];
	assert.deepEqual(latestOnly(jobs).map((j) => j.id), [3, 2]);
});

test('две сборки одной версии остаются обе', () => {
	assert.equal(latestOnly([job(2, 'version', null, '26.3'), job(1, 'version', null, '26.3')]).length, 2);
});
