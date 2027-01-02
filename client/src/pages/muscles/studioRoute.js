export const studioTabs = [
  { value: 'atlas', label: 'Atlas 3D' },
  { value: 'movements', label: 'Chuyển động cơ' },
  { value: 'exercises', label: 'Bài tập' },
];

export function readStudioRoute(params) {
  const exercise = params.get('exercise');
  const movement = params.get('movement');
  const tab = params.get('tab');
  if (exercise || tab === 'exercises') return { tab: 'exercises', id: exercise || '' };
  if (movement || tab === 'movements') return { tab: 'movements', id: movement || '' };
  return { tab: 'atlas', id: '' };
}

export function studioParams(tab, id, muscle) {
  const params = new URLSearchParams();
  if (tab === 'atlas') {
    if (muscle) params.set('muscle', muscle);
  } else {
    params.set('tab', tab);
    if (id) params.set(tab === 'movements' ? 'movement' : 'exercise', id);
  }
  return params;
}

export function exerciseUrl(id) {
  return `/muscles?${studioParams('exercises', id)}`;
}

export function legacyStudioUrl(search) {
  const params = new URLSearchParams(search);
  const tab = params.get('type') === 'movement' ? 'movements' : 'exercises';
  return `/muscles?${studioParams(tab, params.get('id'))}`;
}
