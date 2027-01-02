import assert from 'node:assert/strict';
import test from 'node:test';
import { exerciseUrl, legacyStudioUrl, readStudioRoute, studioParams } from './studioRoute.js';

test('preserves existing exercise and movement links without mixing tabs', () => {
  assert.equal(
    legacyStudioUrl('?type=movement&id=cd-nguc-tren'),
    '/muscles?tab=movements&movement=cd-nguc-tren',
  );
  assert.equal(legacyStudioUrl('?type=exercise&id=hit-dat'), exerciseUrl('hit-dat'));
  assert.equal(legacyStudioUrl(''), '/muscles?tab=exercises');
  assert.equal(readStudioRoute(new URLSearchParams('movement=cd-nguc-tren')).tab, 'movements');
  assert.equal(readStudioRoute(new URLSearchParams('muscle=pectoralis-major')).tab, 'atlas');
  for (const tab of ['movements', 'exercises']) {
    const id = 'a&b?=';
    assert.deepEqual(readStudioRoute(studioParams(tab, id)), { tab, id });
  }
});
