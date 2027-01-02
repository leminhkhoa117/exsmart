import { loadMovementData, normalizeSearchText } from '../muscles/movementData.js';

let labDataPromise = null;

/**
 * Tải dữ liệu cho Phòng chuyển động 3D: 144 bài tập (kèm bước làm, vai trò cơ)
 * + 44 chuyển động cơ (dùng lại loader của tab Chuyển động cơ).
 */
export function loadMovementLabData() {
  if (!labDataPromise) {
    labDataPromise = Promise.all([
      fetch('/anatomy/exercises-movements.json').then((res) => {
        if (!res.ok) throw new Error('Không tải được dữ liệu bài tập 3D.');
        return res.json();
      }),
      loadMovementData(),
    ])
      .then(([raw, movementData]) => {
        const items = Array.isArray(raw?.items) ? raw.items : [];
        const muscleNames =
          raw?.muscleNames && typeof raw.muscleNames === 'object' ? raw.muscleNames : {};
        const byId = new Map(items.map((item) => [item.id, item]));
        const groups = [];
        for (const item of items) {
          const key = item.nhom?.cd || 'Khác';
          let group = groups.find((entry) => entry.nhom === key);
          if (!group) {
            group = { nhom: key, items: [] };
            groups.push(group);
          }
          group.items.push(item);
        }
        return {
          exercise: { items, byId, groups, muscleNames },
          movement: movementData,
        };
      })
      .catch((error) => {
        labDataPromise = null;
        throw error;
      });
  }
  return labDataPromise;
}

/** Vai trò cơ dạng key[] để engine tô màu (chinh/phu/doi/on). */
export function rolesForItem(kind, item) {
  if (!item) return null;
  if (kind === 'movement') {
    const keys = (list) => (list || []).map((role) => role?.key).filter(Boolean);
    return {
      chinh: keys(item.chinh),
      phu: keys(item.phu),
      doi: keys(item.doi),
      on: keys(item.on),
    };
  }
  return {
    chinh: item.chinh || [],
    phu: item.phu || [],
    coTinh: item.coTinh || [],
    doi: item.doi || [],
    on: item.on || [],
  };
}

export function exerciseRoleName(muscleNames, key) {
  if (!key) return '';
  return muscleNames?.[key] || key;
}

export { normalizeSearchText };
