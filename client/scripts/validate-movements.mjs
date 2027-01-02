/**
 * Kiểm tra toàn vẹn dữ liệu tĩnh "Chuyển động cơ" và vai trò cơ bài tập.
 * Chạy (từ client): node scripts/validate-movements.mjs
 * Chạy (từ repo root): node client/scripts/validate-movements.mjs
 * hoặc: npm --prefix client run validate:movements
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const clientDir = path.resolve(here, '..');
const repoRoot = path.resolve(clientDir, '..');

const EXPECTED_MOVEMENT_COUNT = 44;
const EXPECTED_EXERCISE_NAME_COUNT = 144;
const EXPECTED_GROUPS = [
  'Ngực',
  'Vai',
  'Lưng',
  'Tay',
  'Chóp xoay',
  'Thân',
  'Hông và đùi',
  'Cẳng chân',
];
const REQUIRED_MOVEMENT_FIELDS = [
  'id',
  'ten',
  'en',
  'nhom',
  'khop',
  'dai',
  'ngan',
  'chinh',
  'nguon',
  'atlasElements',
  'slugs',
  'fma',
  'lienKet',
  'audio',
];
const ARRAY_FIELDS = new Set(['chinh', 'nguon', 'atlasElements', 'slugs', 'fma']);
const OBJECT_FIELDS = new Set(['lienKet', 'audio']);
const LIEN_KET_KEYS = ['baiChinh', 'baiPhu', 'baiDoiOn'];
const ROLE_GROUPS = ['chinh', 'phu', 'doi', 'on'];
const ROLE_CD_KEYS = ['cdChinh', 'cdLienQuan'];

const issues = [];

function check(condition, message) {
  if (!condition) issues.push(message);
  return Boolean(condition);
}

function readJson(filePath) {
  return JSON.parse(fs.readFileSync(filePath, 'utf8'));
}

function hasOwn(object, key) {
  return Boolean(object) && Object.prototype.hasOwnProperty.call(object, key);
}

function isPlainObject(value) {
  return Boolean(value) && typeof value === 'object' && !Array.isArray(value);
}

const movementsPayload = readJson(
  path.join(clientDir, 'public', 'anatomy', 'muscle-movements.json'),
);
const rolesPayload = readJson(
  path.join(clientDir, 'public', 'anatomy', 'exercise-seed-roles.json'),
);
const atlas = readJson(path.join(clientDir, 'public', 'models', 'human-atlas', 'atlas.json'));
const seed = readJson(path.join(repoRoot, 'server', 'src', 'training', 'exercises_seed.json'));
const { MUSCLES } = await import('../../shared/muscles/index.js');

if (!Array.isArray(movementsPayload?.movements)) {
  throw new Error('muscle-movements.json: thiếu mảng movements.');
}
if (!isPlainObject(movementsPayload.exerciseNames)) {
  throw new Error('muscle-movements.json: thiếu object exerciseNames.');
}
if (!isPlainObject(rolesPayload?.items)) {
  throw new Error('exercise-seed-roles.json: thiếu object items.');
}
if (!Array.isArray(atlas?.concepts) || !Array.isArray(atlas?.parts)) {
  throw new Error('atlas.json: thiếu mảng concepts hoặc parts.');
}
if (!Array.isArray(seed?.exercises)) {
  throw new Error('exercises_seed.json: thiếu mảng exercises.');
}

const movements = movementsPayload.movements;
const exerciseNames = movementsPayload.exerciseNames;
const exerciseNameIds = Object.keys(exerciseNames);
const roleItems = rolesPayload.items;
const roleSlugs = Object.keys(roleItems);

// --- Movements ---------------------------------------------------------------------------

check(
  movements.length === EXPECTED_MOVEMENT_COUNT,
  `movements: cần đủ ${EXPECTED_MOVEMENT_COUNT} mục, thực tế ${movements.length}.`,
);
check(
  movementsPayload.count === movements.length,
  `muscle-movements.json: count=${movementsPayload.count} nhưng movements.length=${movements.length}.`,
);

const movementById = new Map();
const duplicateMovementIds = new Set();
for (const movement of movements) {
  const id = movement?.id;
  if (!id) continue;
  if (movementById.has(id)) duplicateMovementIds.add(id);
  else movementById.set(id, movement);
}
check(
  duplicateMovementIds.size === 0,
  `movements: id trùng ${[...duplicateMovementIds].join(', ')}.`,
);

const conceptIds = new Set(atlas.concepts.map((concept) => concept.id));
const partIds = new Set(atlas.parts.map((part) => part.id));

const usedGroups = new Set();
const uniqueFma = new Set();
const uniqueSlugs = new Set();
const uniqueAtlasElements = new Set();
let movementsWithFma = 0;
let lienKetCount = 0;

for (const movement of movements) {
  const id = movement?.id || '(không có id)';
  if (!isPlainObject(movement)) {
    check(false, `movement ${id}: mục không phải object.`);
    continue;
  }

  const missingFields = REQUIRED_MOVEMENT_FIELDS.filter(
    (field) =>
      !hasOwn(movement, field) || movement[field] === undefined || movement[field] === null,
  );
  if (missingFields.length) {
    check(false, `movement ${id}: thiếu trường bắt buộc ${missingFields.join(', ')}.`);
  }

  for (const field of REQUIRED_MOVEMENT_FIELDS) {
    const value = movement[field];
    if (value === undefined || value === null) continue;
    if (ARRAY_FIELDS.has(field) && !Array.isArray(value)) {
      check(false, `movement ${id}: trường ${field} phải là mảng.`);
    }
    if (OBJECT_FIELDS.has(field) && !isPlainObject(value)) {
      check(false, `movement ${id}: trường ${field} phải là object.`);
    }
  }

  if (Array.isArray(movement.chinh)) {
    check(
      movement.chinh.length >= 1,
      `movement ${id}: chinh phải có ít nhất 1 cơ (hiện có ${movement.chinh.length}).`,
    );
  }

  if (!EXPECTED_GROUPS.includes(movement.nhom)) {
    check(false, `movement ${id}: nhóm "${movement.nhom}" không thuộc 8 nhóm hợp lệ.`);
  } else {
    usedGroups.add(movement.nhom);
  }

  if (Array.isArray(movement.fma)) {
    if (movement.fma.length > 0) movementsWithFma += 1;
    for (const fma of movement.fma) {
      uniqueFma.add(fma);
      if (!conceptIds.has(fma)) {
        check(false, `movement ${id}: fma "${fma}" không có trong atlas.concepts.`);
      }
    }
  }

  if (Array.isArray(movement.atlasElements)) {
    for (const element of movement.atlasElements) {
      uniqueAtlasElements.add(element);
      if (!partIds.has(element)) {
        check(false, `movement ${id}: atlasElements "${element}" không có trong atlas.parts.`);
      }
    }
  }

  if (Array.isArray(movement.slugs)) {
    for (const slug of movement.slugs) {
      uniqueSlugs.add(slug);
      if (!hasOwn(MUSCLES, slug)) {
        check(false, `movement ${id}: slug "${slug}" không có trong shared/muscles.`);
      }
    }
  }

  if (isPlainObject(movement.lienKet)) {
    for (const key of LIEN_KET_KEYS) {
      const list = movement.lienKet[key];
      if (!Array.isArray(list)) {
        check(false, `movement ${id}: lienKet.${key} phải là mảng.`);
        continue;
      }
      for (const exerciseId of list) {
        lienKetCount += 1;
        if (!hasOwn(exerciseNames, exerciseId)) {
          check(
            false,
            `movement ${id}: lienKet.${key} "${exerciseId}" không có trong exerciseNames.`,
          );
        }
      }
    }
  }
}

// --- Exercise names (movements payload) ---------------------------------------------------

check(
  exerciseNameIds.length === EXPECTED_EXERCISE_NAME_COUNT,
  `exerciseNames: cần đủ ${EXPECTED_EXERCISE_NAME_COUNT} mục, thực tế ${exerciseNameIds.length}.`,
);

// --- Seed roles ---------------------------------------------------------------------------

check(
  rolesPayload.count === roleSlugs.length,
  `exercise-seed-roles.json: count=${rolesPayload.count} nhưng số items=${roleSlugs.length}.`,
);

const seedSlugSet = new Set(seed.exercises.map((exercise) => exercise?.slug).filter(Boolean));
check(
  seed.count === seed.exercises.length,
  `exercises_seed.json: count=${seed.count} nhưng số exercises=${seed.exercises.length}.`,
);

let roleMuscleRefs = 0;
let roleMovementLinks = 0;

for (const slug of roleSlugs) {
  const role = roleItems[slug];
  if (!isPlainObject(role)) {
    check(false, `seed roles "${slug}": giá trị không phải object.`);
    continue;
  }

  if (!seedSlugSet.has(slug)) {
    check(false, `seed roles "${slug}": không có trong exercises_seed.json.`);
  }

  if (!hasOwn(exerciseNames, role.aptId)) {
    check(false, `seed roles "${slug}": aptId "${role.aptId}" không có trong exerciseNames.`);
  }

  for (const groupKey of ROLE_GROUPS) {
    const list = role[groupKey];
    if (!Array.isArray(list)) {
      check(false, `seed roles "${slug}": ${groupKey} phải là mảng.`);
      continue;
    }
    for (const item of list) {
      if (!item || typeof item !== 'object') {
        check(false, `seed roles "${slug}": ${groupKey} có phần tử không phải object.`);
        continue;
      }
      if (item.slug === null || item.slug === undefined || item.slug === '') continue;
      roleMuscleRefs += 1;
      if (!hasOwn(MUSCLES, item.slug)) {
        check(
          false,
          `seed roles "${slug}": ${groupKey} slug "${item.slug}" không có trong shared/muscles.`,
        );
      }
    }
  }

  for (const cdKey of ROLE_CD_KEYS) {
    const list = role[cdKey];
    if (!Array.isArray(list)) {
      check(false, `seed roles "${slug}": ${cdKey} phải là mảng.`);
      continue;
    }
    for (const item of list) {
      roleMovementLinks += 1;
      const movementId = item?.id;
      if (!movementById.has(movementId)) {
        check(
          false,
          `seed roles "${slug}": ${cdKey} "${movementId}" không trỏ tới movement id hợp lệ.`,
        );
      }
    }
  }
}

// --- Module movementData.js (thuần JS, chạy được trong Node không có DOM) ------------------

const movementData = await import('../src/pages/muscles/movementData.js');
const expectedExports = [
  'normalizeSearchText',
  'loadMovementData',
  'loadSeedRoles',
  'movementsForMuscle',
  'movementsForFma',
];
for (const name of expectedExports) {
  check(typeof movementData[name] === 'function', `movementData.js: thiếu export hàm ${name}.`);
}
if (typeof movementData.normalizeSearchText === 'function') {
  check(
    movementData.normalizeSearchText('  Cơ Ngực Đỡ  ') === 'co nguc do',
    'movementData.js: normalizeSearchText("  Cơ Ngực Đỡ  ") phải trả về "co nguc do".',
  );
}

// --- Phòng chuyển động 3D: exercises-movements.json + tài nguyên engine ------------------

const exMovPath = path.join(clientDir, 'public', 'anatomy', 'exercises-movements.json');
let exMov = null;
try {
  exMov = readJson(exMovPath);
} catch {
  check(false, 'exercises-movements.json: không đọc được hoặc JSON không hợp lệ.');
}
const exMovItems = Array.isArray(exMov?.items) ? exMov.items : [];
const exMovMuscleNames = isPlainObject(exMov?.muscleNames) ? exMov.muscleNames : {};
const exMovIds = new Set();
let exMovRoleRefs = 0;

check(
  exMovItems.length === EXPECTED_EXERCISE_NAME_COUNT,
  `exercises-movements.json: cần ${EXPECTED_EXERCISE_NAME_COUNT} bài, thực tế ${exMovItems.length}.`,
);
for (const item of exMovItems) {
  if (!isPlainObject(item) || typeof item.id !== 'string' || !item.id) {
    check(false, 'exercises-movements.json: có phần tử thiếu id.');
    continue;
  }
  check(!exMovIds.has(item.id), `exercises-movements.json: trùng id "${item.id}".`);
  exMovIds.add(item.id);
  check(
    hasOwn(exerciseNames, item.id),
    `exercises-movements.json: id "${item.id}" không có trong exerciseNames.`,
  );
  check(
    Array.isArray(item.lam) && item.lam.length > 0,
    `exercises-movements.json: "${item.id}" thiếu bước thực hiện (lam).`,
  );
  const assigned = new Set();
  for (const groupKey of ROLE_GROUPS) {
    for (const muscleKey of item[groupKey] || []) {
      check(!assigned.has(muscleKey), `${item.id}: trùng vai trò cơ "${muscleKey}".`);
      assigned.add(muscleKey);
      exMovRoleRefs += 1;
      check(
        hasOwn(exMovMuscleNames, muscleKey),
        `exercises-movements.json: "${item.id}" thiếu tên cơ cho "${muscleKey}".`,
      );
    }
  }
  for (const muscle of item.coTinh || []) {
    check(
      item.phu?.includes(muscle) || item.on?.includes(muscle),
      `${item.id}: cơ co tĩnh "${muscle}" thiếu vai trò hỗ trợ hoặc ổn định.`,
    );
  }
  if (item.id === 'deadlift' || item.id.startsWith('deadlift-')) {
    for (const muscle of ['Longissimus thoracis muscle', 'Iliocostalis lumborum muscle']) {
      check(
        item.phu?.includes(muscle) && item.coTinh?.includes(muscle),
        `${item.id}: thiếu cơ phụ co tĩnh "${muscle}".`,
      );
    }
  }
  const links = new Set(item.cd);
  for (const movement of movements) {
    const linked =
      movement.lienKet?.baiChinh?.includes(item.id) || movement.lienKet?.baiPhu?.includes(item.id);
    check(
      links.has(movement.id) === linked,
      `${item.id}: liên kết hai chiều không khớp với ${movement.id}.`,
    );
  }
}
const labById = new Map(exMovItems.map((item) => [item.id, item]));
for (const slug of roleSlugs) {
  const seedRole = roleItems[slug];
  const item = labById.get(seedRole?.aptId);
  if (!item) continue;
  check(seedRole.ghiChuCo === item.ghiChuCo, `${slug}: ghi chú cơ không khớp với mô phỏng.`);
  for (const group of ROLE_GROUPS) {
    const keys = item[group] || [];
    const roles = seedRole[group];
    check(
      keys.length === roles?.length &&
        keys.every(
          (key, i) =>
            roles[i]?.vi === exMovMuscleNames[key] &&
            Boolean(roles[i]?.coTinh) === Boolean(item.coTinh?.includes(key)),
        ),
      `${slug}: nhóm "${group}" không khớp với mô phỏng ${item.id}.`,
    );
  }
}
for (const id of exerciseNameIds) {
  check(exMovIds.has(id), `exercises-movements.json: thiếu bài tập "${id}".`);
}

const movementAssetFiles = [
  ['public/movements/anatomy-for-pt.glb', 5_000_000],
  ['public/movements/khop.json', 100_000],
  ['public/movements/khopbin.bin', 2_000_000],
  ['src/pages/movements/engine/movementEngine.generated.js', 1_000_000],
  ['src/pages/movements/MovementLabPage.jsx', 2_000],
  ['src/pages/movements/movementLabData.js', 500],
];
for (const [relative, minBytes] of movementAssetFiles) {
  const absolute = path.join(clientDir, ...relative.split('/'));
  if (!fs.existsSync(absolute)) {
    check(false, `Thiếu tài nguyên phòng chuyển động 3D: ${relative}`);
    continue;
  }
  const size = fs.statSync(absolute).size;
  check(
    size >= minBytes,
    `Tài nguyên phòng chuyển động 3D quá nhỏ: ${relative} (${size} < ${minBytes} bytes).`,
  );
}

// --- Kết quả ------------------------------------------------------------------------------

if (issues.length) {
  console.error(`Không đạt ${issues.length} kiểm tra dữ liệu chuyển động cơ:`);
  for (const issue of issues) console.error(`- ${issue}`);
  process.exit(1);
}

console.log(
  `Movements OK: ${movements.length} movements, ${usedGroups.size}/8 nhóm (${[...usedGroups].join(', ')}).`,
);
console.log(
  `  FMA concepts: ${uniqueFma.size}; movements có FMA: ${movementsWithFma}/${movements.length} (${movements.length - movementsWithFma} chưa có); slug cơ: ${uniqueSlugs.size}; atlas parts: ${uniqueAtlasElements.size}.`,
);
console.log(
  `  exerciseNames: ${exerciseNameIds.length}; liên kết bài tập (lienKet): ${lienKetCount}.`,
);
console.log(
  `Seed roles OK: ${roleSlugs.length} bài (count=${rolesPayload.count}), khớp ${seed.exercises.length} bài seed; tham chiếu cơ: ${roleMuscleRefs}, liên kết chuyển động: ${roleMovementLinks}.`,
);
console.log(`Module movementData.js OK: ${expectedExports.length} export hàm.`);
console.log(
  `Phòng chuyển động 3D OK: ${exMovIds.size} bài tập, ${Object.keys(exMovMuscleNames).length} tên cơ, ${exMovRoleRefs} tham chiếu vai trò cơ, ${movementAssetFiles.length} tài nguyên engine.`,
);
