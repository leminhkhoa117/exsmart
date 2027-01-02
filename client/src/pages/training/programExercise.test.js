import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { MUSCLE_LABELS_VI } from '../../../../shared/training/planner.js';
import { appendExercise, matchingRoles, programExercise } from './programExercise.js';
import { exerciseGuides } from './exerciseGuides.js';

const json = (path) => JSON.parse(readFileSync(new URL(path, import.meta.url), 'utf8'));
const roles = json('../../../public/anatomy/exercise-seed-roles.json');
const { items } = json('../../../public/anatomy/exercises-movements.json');
const exercises = json('../../../../server/src/training/exercises_seed.json').exercises.map(
  (seed) => ({ ...seed, _id: seed.slug }),
);

test('all 144 studio items have a planner muscle and round-trip only exact variants', () => {
  assert.equal(items.length, 144);
  const matches = exercises.filter(({ slug }) => matchingRoles(roles, slug));
  assert.equal(matches.length, 56);
  for (const { slug } of exercises) {
    const demo = matchingRoles(roles, slug);
    if (demo)
      assert.ok(
        items.some((item) => item.id === demo.aptId),
        slug,
      );
    else assert.ok(exerciseGuides[slug]?.length >= 3, slug);
  }
  for (const item of items) {
    const entry = programExercise({ item, exercises, roles });
    assert.ok(MUSCLE_LABELS_VI[entry.muscleGroup], item.id);
    if (entry.exerciseId) {
      assert.equal(matchingRoles(roles, entry.exerciseId).aptId, item.id);
      assert.deepEqual(
        entry,
        programExercise({ exercise: exercises.find((e) => e._id === entry.exerciseId) }),
      );
    } else {
      assert.equal(entry.name, item.ten);
      assert.equal(Object.hasOwn(entry, 'exerciseId'), false);
    }
  }
  for (const slug of [
    'high-cable-crossover',
    'low-cable-crossover',
    'chest-supported-row',
    'overhead-triceps-extension',
  ]) {
    assert.equal(matchingRoles(roles, slug), undefined);
  }
  assert.equal(matchingRoles(roles, 'cable-fly').aptId, 'ep-nguc-cap');
});

test('append targets one day, retains cardio and zero values, sends only days', () => {
  const entry = {
    exerciseId: 'id',
    name: 'Đẩy ngực',
    sets: 2,
    targetRir: 0,
    restSec: 0,
    repRange: { min: 5, max: 8 },
  };
  const days = [
    { name: 'A', exercises: [entry] },
    { name: 'B', exercises: [], cardio: [{ activity: 'running', notes: 'easy' }] },
  ];
  const patch = appendExercise(days, 1, entry);
  assert.deepEqual(patch, { days: [days[0], { ...days[1], exercises: [entry] }] });
  assert.deepEqual(days[1].exercises, []);
  assert.throws(() => appendExercise(days, 0, { ...entry, name: 'renamed' }), /đã có/);
  assert.throws(() => appendExercise(days, 0, { name: ' day  NGUC ' }), /đã có/);
  assert.throws(
    () => appendExercise(days, 1, { ...entry, repRange: { min: 8, max: 5 } }),
    /tối thiểu/,
  );
  assert.throws(() => appendExercise(days, 2, entry), /buổi tập/);
});
