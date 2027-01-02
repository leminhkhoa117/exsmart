/**
 * Dữ liệu tĩnh cho mục "Chuyển động cơ" (/muscles) và vai trò cơ chi tiết trong
 * Thư viện bài tập. Module thuần JS: không import React, không cần DOM.
 */

const MOVEMENTS_URL = '/anatomy/muscle-movements.json';
const SEED_ROLES_URL = '/anatomy/exercise-seed-roles.json';

const GROUP_ORDER = ['Ngực', 'Vai', 'Lưng', 'Tay', 'Chóp xoay', 'Thân', 'Hông và đùi', 'Cẳng chân'];

let movementDataPromise = null;
let seedRolesPromise = null;

/**
 * Chuẩn hoá chuỗi tìm kiếm tiếng Việt: bỏ dấu, đ → d, chữ thường, gộp khoảng trắng.
 */
export function normalizeSearchText(value) {
  return String(value ?? '')
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .toLowerCase()
    .replace(/đ/g, 'd')
    .replace(/\s+/g, ' ')
    .trim();
}

async function fetchJson(url, label) {
  let res;
  try {
    res = await fetch(url);
  } catch (error) {
    const reason = error?.message ? `: ${error.message}` : '';
    throw new Error(`Không tải được ${label}${reason}`);
  }
  if (!res.ok) {
    throw new Error(`Không tải được ${label} (HTTP ${res.status}).`);
  }
  try {
    return await res.json();
  } catch {
    throw new Error(`Không tải được ${label}: dữ liệu JSON không hợp lệ.`);
  }
}

function hasOwn(object, key) {
  return Boolean(object) && Object.prototype.hasOwnProperty.call(object, key);
}

function addToIndex(index, key, movement) {
  if (!key) return;
  if (!hasOwn(index, key)) index[key] = [];
  const list = index[key];
  if (!list.includes(movement)) list.push(movement);
}

function buildGroups(movements) {
  const buckets = new Map();
  for (const movement of movements) {
    const nhom = typeof movement?.nhom === 'string' && movement.nhom ? movement.nhom : 'Khác';
    if (!buckets.has(nhom)) buckets.set(nhom, []);
    buckets.get(nhom).push(movement);
  }

  const knownGroups = GROUP_ORDER.filter((nhom) => buckets.has(nhom));
  const unknownGroups = [...buckets.keys()].filter((nhom) => !GROUP_ORDER.includes(nhom));
  const groupOrder = [...knownGroups, ...unknownGroups];

  return {
    groups: groupOrder.map((nhom) => ({ nhom, movements: buckets.get(nhom) })),
    groupOrder,
  };
}

function buildMovementData(payload) {
  if (!payload || !Array.isArray(payload.movements)) {
    throw new Error('Không tải được dữ liệu chuyển động cơ: thiếu danh sách movements.');
  }
  if (!payload.exerciseNames || typeof payload.exerciseNames !== 'object') {
    throw new Error('Không tải được dữ liệu chuyển động cơ: thiếu exerciseNames.');
  }

  const movements = payload.movements;
  const exerciseNames = payload.exerciseNames;
  const byId = new Map();
  const bySlug = {};
  const byFma = {};

  for (const movement of movements) {
    byId.set(movement.id, movement);
    for (const slug of movement.slugs || []) addToIndex(bySlug, slug, movement);
    for (const fma of movement.fma || []) addToIndex(byFma, fma, movement);
  }

  const { groups, groupOrder } = buildGroups(movements);

  return {
    movements,
    exerciseNames,
    byId,
    bySlug,
    byFma,
    groups,
    groupOrder,
  };
}

/**
 * Tải dữ liệu chuyển động cơ (cache module-level; lỗi thì reset cache để lần sau thử lại).
 */
export function loadMovementData() {
  if (!movementDataPromise) {
    movementDataPromise = fetchJson(MOVEMENTS_URL, 'dữ liệu chuyển động cơ')
      .then((payload) => buildMovementData(payload))
      .catch((error) => {
        movementDataPromise = null;
        throw error;
      });
  }
  return movementDataPromise;
}

/**
 * Tải dữ liệu vai trò cơ chi tiết của bài tập seed (cache module-level; lỗi thì reset cache).
 */
export function loadSeedRoles() {
  if (!seedRolesPromise) {
    seedRolesPromise = fetchJson(SEED_ROLES_URL, 'dữ liệu vai trò cơ bài tập')
      .then((payload) => {
        if (
          !payload ||
          !payload.items ||
          typeof payload.items !== 'object' ||
          Array.isArray(payload.items)
        ) {
          throw new Error('Không tải được dữ liệu vai trò cơ bài tập: thiếu danh sách items.');
        }
        const items = payload.items;
        return {
          note: typeof payload.note === 'string' ? payload.note : '',
          source: typeof payload.source === 'string' ? payload.source : '',
          count: Number.isFinite(payload.count) ? payload.count : Object.keys(items).length,
          items,
        };
      })
      .catch((error) => {
        seedRolesPromise = null;
        throw error;
      });
  }
  return seedRolesPromise;
}

export function movementsForMuscle(data, slug) {
  if (!data || !slug) return [];
  const index = data.bySlug;
  if (!hasOwn(index, slug)) return [];
  return index[slug] || [];
}

export function movementsForFma(data, fma) {
  if (!data || !fma) return [];
  const index = data.byFma;
  if (!hasOwn(index, fma)) return [];
  return index[fma] || [];
}
