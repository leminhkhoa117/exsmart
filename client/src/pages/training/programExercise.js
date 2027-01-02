import { normalizeSearchText } from '../muscles/movementData.js';

// These role matches share anatomy but the demonstrations use different equipment
// (dumbbells instead of a machine, cable instead of a dumbbell) or cable angles.
const variants = new Set([
  'chest-supported-row',
  'overhead-triceps-extension',
  'high-cable-crossover',
  'low-cable-crossover',
]);

// Reviewed against the equipment and instructions in the source model.
const additionalDemos = new Map([
  ['lat-pulldown', 'keo-cap-tren-xuong'],
  ['machine-row', 'keo-ngang-may'],
  ['rear-delt-fly', 'dang-vai-sau'],
  ['cable-woodchop', 'chat-go-cap'],
]);

export function matchingRoles(seedRoles, slug) {
  if (additionalDemos.has(slug)) return { aptId: additionalDemos.get(slug) };
  return variants.has(slug) ? undefined : seedRoles?.items?.[slug];
}

const muscleGroups = [
  [/pectoralis/, 'chest'],
  [/triceps/, 'triceps'],
  [/deltoid|infraspinatus/, 'shoulders'],
  [/vastus/, 'quads'],
  [/latissimus|rhomboid|trapezius|longissimus/, 'back'],
  [/gluteus/, 'glutes'],
  [/biceps brachii|brachialis/, 'biceps'],
  [/biceps femoris/, 'hamstrings'],
  [/adductor/, 'thigh-inner'],
  [/gastrocnemius/, 'calves'],
  [/abdomin|psoas/, 'core'],
];

export function programExercise({ item, exercise, exercises, roles }) {
  const seed =
    exercise || exercises.find(({ slug }) => matchingRoles(roles, slug)?.aptId === item.id);
  if (seed) {
    return { exerciseId: seed._id, name: seed.nameVi, muscleGroup: seed.primaryMuscles[0] };
  }
  const primary = item.chinh[0].toLowerCase();
  return {
    name: item.ten,
    muscleGroup: muscleGroups.find(([pattern]) => pattern.test(primary))?.[1],
  };
}

export function containsExercise(day, entry) {
  return day.exercises.some(
    (existing) =>
      (entry.exerciseId && existing.exerciseId === entry.exerciseId) ||
      normalizeSearchText(existing.name) === normalizeSearchText(entry.name),
  );
}

export function appendExercise(days, index, entry) {
  if (!days[index]) throw new Error('Không tìm thấy buổi tập.');
  if (containsExercise(days[index], entry)) throw new Error('Bài này đã có trong buổi tập.');
  if (entry.repRange.min > entry.repRange.max) {
    throw new Error('Số lần tối thiểu phải nhỏ hơn hoặc bằng số lần tối đa.');
  }
  return {
    days: days.map((day, i) =>
      i === index ? { ...day, exercises: [...day.exercises, entry] } : day,
    ),
  };
}
