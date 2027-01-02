import { useEffect, useMemo, useState } from 'react';
import { Link, useSearchParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { Card, Icon, PageHeader, Spinner } from '../../components/ui.jsx';
import { listExercises } from '../../api/training.js';
import { loadSeedRoles } from '../muscles/movementData.js';
import { MUSCLE_LABELS_VI } from '@shared/training/planner.js';
import ExerciseGuide from './ExerciseGuide.jsx';
import AddToProgramButton from './AddToProgramButton.jsx';
import { matchingRoles } from './programExercise.js';

const MUSCLES = Object.entries(MUSCLE_LABELS_VI);

const ROLE_GROUPS = [
  {
    key: 'phu',
    label: 'Phụ',
    chipClass: 'bg-amber-100 text-amber-800 dark:bg-amber-950/50 dark:text-amber-200',
  },
  {
    key: 'doi',
    label: 'Đối kháng',
    chipClass: 'bg-sky-100 text-sky-800 dark:bg-sky-950/50 dark:text-sky-200',
  },
  {
    key: 'on',
    label: 'Ổn định',
    chipClass: 'bg-emerald-100 text-emerald-800 dark:bg-emerald-950/50 dark:text-emerald-200',
  },
];

function mergeMovements(roles) {
  const seen = new Set();
  const items = [];
  [...(roles.cdChinh || []), ...(roles.cdLienQuan || [])].forEach((movement) => {
    if (!movement?.id || seen.has(movement.id)) return;
    seen.add(movement.id);
    items.push(movement);
  });
  return items;
}

function ExerciseRoleDetails({ roles }) {
  const movements = useMemo(() => mergeMovements(roles), [roles]);
  const groups = ROLE_GROUPS.map((group) => ({ ...group, items: roles[group.key] || [] })).filter(
    (group) => group.items.length > 0,
  );

  return (
    <div className="mt-2 border-t border-line pt-2">
      {roles.chinh?.length > 0 && (
        <div>
          <p className="text-[11px] font-semibold text-slate-500 dark:text-slate-400">
            Cơ chính (chi tiết)
          </p>
          <div className="mt-1 flex flex-wrap gap-1">
            {roles.chinh.map((role, index) => (
              <span
                key={`${role.vi}-${index}`}
                className="inline-flex items-center rounded-full bg-brand-50 px-2 py-0.5 text-[11px] font-medium text-brand-700 dark:bg-brand-950/60 dark:text-brand-300"
              >
                {role.vi}
              </span>
            ))}
          </div>
        </div>
      )}
      <details className="mt-2 text-xs">
        <summary className="cursor-pointer select-none font-medium text-slate-600 hover:text-brand-700 dark:text-slate-300 dark:hover:text-brand-300">
          Vai trò cơ &amp; chuyển động cơ
        </summary>
        <div className="mt-2 space-y-2">
          {roles.ghiChuCo && <p>{roles.ghiChuCo}</p>}
          {groups.map((group) => (
            <div key={group.key}>
              <p className="mb-1 text-[11px] font-semibold text-slate-500 dark:text-slate-400">
                {group.label}
              </p>
              <div className="flex flex-wrap gap-1">
                {group.items.map((role, index) => (
                  <span
                    key={`${role.vi}-${index}`}
                    className={`inline-flex items-center rounded-full px-2 py-0.5 text-[11px] font-medium ${group.chipClass}`}
                  >
                    {role.vi}
                    {role.coTinh && ' · co tĩnh'}
                  </span>
                ))}
              </div>
            </div>
          ))}
          {movements.length > 0 && (
            <div>
              <p className="mb-1 text-[11px] font-semibold text-slate-500 dark:text-slate-400">
                Chuyển động cơ liên quan
              </p>
              <div className="flex flex-wrap gap-1">
                {movements.map((movement) => (
                  <Link
                    key={movement.id}
                    to={`/muscles?tab=movements&movement=${movement.id}`}
                    className="inline-flex items-center rounded-full border border-line bg-surface-2 px-2 py-0.5 text-[11px] font-medium text-slate-700 hover:border-brand-400 hover:text-brand-700 dark:text-slate-200 dark:hover:text-brand-300"
                  >
                    {movement.ten}
                  </Link>
                ))}
              </div>
            </div>
          )}
          <p className="text-[11px] text-slate-500 dark:text-slate-400">
            Tham khảo Anatomy for PT · Exsmart hiệu chỉnh theo kỹ thuật mô tả
          </p>
        </div>
      </details>
    </div>
  );
}

export default function ExerciseLibraryPage() {
  const [searchParams] = useSearchParams();
  const urlQuery = searchParams.get('q') || '';
  const [search, setSearch] = useState(() => searchParams.get('q') || '');
  const [muscle, setMuscle] = useState('');
  const [equipment, setEquipment] = useState('');

  useEffect(() => {
    setSearch(urlQuery);
  }, [urlQuery]);

  const exercisesQuery = useQuery({ queryKey: ['exercises'], queryFn: () => listExercises() });
  const all = useMemo(() => exercisesQuery.data?.exercises || [], [exercisesQuery.data]);
  const rolesQuery = useQuery({
    queryKey: ['anatomy', 'exercise-seed-roles'],
    queryFn: loadSeedRoles,
    staleTime: Infinity,
  });
  const seedRoles = rolesQuery.data;

  const equipmentList = useMemo(
    () => Array.from(new Set(all.flatMap((exercise) => exercise.equipment || []))).sort(),
    [all],
  );

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return all.filter((exercise) => {
      if (muscle && !exercise.primaryMuscles?.includes(muscle)) return false;
      if (equipment && !exercise.equipment?.includes(equipment)) return false;
      if (!q) return true;
      return exercise.nameVi.toLowerCase().includes(q) || exercise.nameEn.toLowerCase().includes(q);
    });
  }, [all, search, muscle, equipment]);

  return (
    <div>
      <PageHeader
        subtitle={`${all.length} bài tập với tên Việt/Anh, nhóm cơ và dụng cụ. Dùng khi chỉnh sửa giáo án.`}
      />

      <Card className="mb-2">
        <div className="grid gap-2 sm:grid-cols-[1fr_auto_auto]">
          <div className="relative">
            <input
              className="input pl-9"
              placeholder="Tìm bài tập..."
              value={search}
              onChange={(e) => setSearch(e.target.value)}
            />
            <Icon
              name="search"
              className="absolute left-3 top-3 h-4 w-4 text-slate-500 dark:text-slate-400"
            />
          </div>
          <select className="select" value={muscle} onChange={(e) => setMuscle(e.target.value)}>
            <option value="">Tất cả nhóm cơ</option>
            {MUSCLES.map(([value, label]) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </select>
          <select
            className="select"
            value={equipment}
            onChange={(e) => setEquipment(e.target.value)}
          >
            <option value="">Tất cả dụng cụ</option>
            {equipmentList.map((item) => (
              <option key={item} value={item}>
                {item}
              </option>
            ))}
          </select>
        </div>
      </Card>

      <p className="mb-4 text-xs text-slate-500 dark:text-slate-400">
        <Link to="/muscles?tab=movements" className="link">
          Xem 44 chuyển động cơ
        </Link>
        {' · '}
        <Link to="/muscles?tab=exercises" className="link">
          Khám phá 144 bài tập 3D
        </Link>
      </p>

      {exercisesQuery.isLoading ? (
        <Card>
          <Spinner />
        </Card>
      ) : (
        <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
          {filtered.map((exercise) => (
            <Card key={exercise._id} className="hover-lift flex flex-col">
              <div className="flex items-start justify-between gap-2">
                <div>
                  <h3 className="text-sm font-bold text-slate-900 dark:text-white">
                    {exercise.nameVi}
                  </h3>
                  <p className="text-xs text-slate-500 dark:text-slate-400">{exercise.nameEn}</p>
                </div>
                <span
                  className={`badge ${
                    exercise.isCompound
                      ? 'bg-brand-50 text-brand-700 dark:bg-brand-950 dark:text-brand-300'
                      : 'bg-slate-100 text-slate-500 dark:bg-slate-800 dark:text-slate-400'
                  }`}
                >
                  {exercise.isCompound ? 'Compound' : 'Isolation'}
                </span>
              </div>
              <div className="mt-2 flex flex-wrap gap-1">
                {(exercise.primaryMuscles || []).map((m) => (
                  <span
                    key={m}
                    className="badge bg-brand-50/70 text-brand-700 dark:bg-brand-950/50 dark:text-brand-300"
                  >
                    {MUSCLE_LABELS_VI[m] || m}
                  </span>
                ))}
                {(exercise.secondaryMuscles || []).slice(0, 3).map((m) => (
                  <span
                    key={m}
                    className="badge bg-slate-100 text-slate-500 dark:bg-slate-800 dark:text-slate-400"
                  >
                    {MUSCLE_LABELS_VI[m] || m}
                  </span>
                ))}
              </div>
              <p className="mt-2 text-xs text-slate-500 dark:text-slate-400">
                Dụng cụ: {(exercise.equipment || []).join(', ') || '—'}
              </p>
              {seedRoles?.items?.[exercise.slug] && (
                <ExerciseRoleDetails roles={seedRoles.items[exercise.slug]} />
              )}
              <div className="mt-auto flex flex-wrap items-center justify-between gap-2 pt-3">
                <ExerciseGuide
                  exercise={exercise}
                  roles={matchingRoles(seedRoles, exercise.slug)}
                />
                <AddToProgramButton exercise={exercise} />
              </div>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
