import { useEffect, useId, useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import { EmptyState, Icon, Spinner } from '../../components/ui.jsx';
import { loadMovementData, normalizeSearchText } from './movementData.js';

const EXERCISE_GROUPS = [
  { key: 'baiChinh', label: 'Bài chính' },
  { key: 'baiPhu', label: 'Bài phụ' },
  { key: 'baiDoiOn', label: 'Đối kháng / ổn định' },
];

const ROLE_GROUPS = [
  { key: 'chinh', title: 'Cơ chính', dot: 'bg-brand-500' },
  { key: 'phu', title: 'Cơ phụ', dot: 'bg-amber-500' },
  { key: 'doi', title: 'Đối kháng', dot: 'bg-sky-600' },
  { key: 'on', title: 'Ổn định', dot: 'bg-emerald-500' },
];

const MOVEMENT_FIELDS = [
  { key: 'khop', label: 'Chuyển động khớp' },
  { key: 'dai', label: 'Cơ dài nhất' },
  { key: 'ngan', label: 'Cơ ngắn nhất' },
];

function movementSearchBlob(movement) {
  return normalizeSearchText(
    [
      movement?.ten,
      movement?.en,
      movement?.khop,
      movement?.nhom,
      ...(movement?.chinh || []).map((role) => role?.vi),
    ]
      .filter(Boolean)
      .join(' '),
  );
}

function uniqueIds(list) {
  if (!Array.isArray(list)) return [];
  return [...new Set(list.filter(Boolean))];
}

function chipClass(active) {
  return [
    'rounded-full border px-2.5 py-1 text-xs font-semibold transition',
    active
      ? 'border-brand-600 bg-brand-600 text-white dark:border-brand-400 dark:bg-brand-500 dark:text-[color:var(--ts-on-accent-500)]'
      : 'border-line bg-surface text-slate-600 hover:bg-surface-2/70 dark:border-white/10 dark:text-slate-300 dark:hover:bg-white/[0.06]',
  ].join(' ');
}

function RoleChip({ role, onOpen }) {
  const label = role?.vi || role?.key || 'Cơ chưa rõ tên';
  const extra = role?.exsmartVi && role.exsmartVi !== role?.vi ? role.exsmartVi : '';
  // Chỉ chip có FMA concept trong atlas Exsmart mới mở được (slug đơn thuần có thể chưa có mesh).
  const clickable = Boolean(role?.fma);
  const base =
    'inline-flex flex-wrap items-baseline gap-x-1.5 gap-y-0.5 rounded-lg border px-2.5 py-1 text-left text-xs';
  const content = (
    <>
      <span className="font-semibold text-slate-800 dark:text-slate-100">{label}</span>
      {extra && <span className="text-[11px] text-slate-500 dark:text-slate-400">{extra}</span>}
      {clickable && (
        <span aria-hidden="true" className="text-slate-400 dark:text-slate-500">
          ↗
        </span>
      )}
    </>
  );

  if (!clickable) {
    return (
      <span
        className={`${base} border-line bg-surface-2/50 text-slate-700 dark:border-white/10 dark:bg-white/[0.04]`}
      >
        {content}
      </span>
    );
  }

  return (
    <button
      type="button"
      onClick={() => onOpen?.(role)}
      aria-label={`Xem ${label} trong Atlas 3D`}
      className={`${base} cursor-pointer border-line bg-surface text-slate-700 transition hover:border-brand-400 hover:bg-brand-50/60 dark:border-white/10 dark:bg-white/[0.04] dark:text-slate-200 dark:hover:border-brand-400 dark:hover:bg-brand-950/40`}
    >
      {content}
    </button>
  );
}

export default function MuscleMovementsPanel({ activeId = '', onSelect, onShowInAtlas }) {
  const searchId = useId();
  const atlasNoteId = useId();
  const sourceHeadingId = useId();
  const exercisesHeadingId = useId();

  const [data, setData] = useState(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);
  const [reloadKey, setReloadKey] = useState(0);
  const [query, setQuery] = useState('');
  const [group, setGroup] = useState('');
  const [fallbackId, setFallbackId] = useState('');

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    loadMovementData()
      .then((loaded) => {
        if (cancelled) return;
        setData(loaded);
        setLoading(false);
      })
      .catch((err) => {
        if (cancelled) return;
        setError(err instanceof Error ? err : new Error('Không tải được dữ liệu chuyển động cơ.'));
        setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [reloadKey]);

  const searchBlobs = useMemo(() => {
    const map = new Map();
    for (const movement of data?.movements || []) {
      map.set(movement.id, movementSearchBlob(movement));
    }
    return map;
  }, [data]);

  const normalizedQuery = useMemo(() => normalizeSearchText(query), [query]);

  const filtered = useMemo(() => {
    const movements = data?.movements || [];
    return movements.filter((movement) => {
      if (group && movement.nhom !== group) return false;
      if (!normalizedQuery) return true;
      return (searchBlobs.get(movement.id) || '').includes(normalizedQuery);
    });
  }, [data, group, normalizedQuery, searchBlobs]);

  const filteredGroups = useMemo(() => {
    if (!data) return [];
    const ids = new Set(filtered.map((movement) => movement.id));
    return data.groups
      .map((entry) => ({
        nhom: entry.nhom,
        movements: entry.movements.filter((movement) => ids.has(movement.id)),
      }))
      .filter((entry) => entry.movements.length > 0);
  }, [data, filtered]);

  const activeMovement = activeId && data ? data.byId.get(activeId) || null : null;
  const fallbackMovement = fallbackId && data ? data.byId.get(fallbackId) || null : null;
  // Mục đang xem: ưu tiên activeId từ URL, kế đến mục người dùng vừa bấm,
  // cuối cùng là mục đầu tiên của danh sách đang lọc (không tự gọi onSelect).
  const selected = activeMovement || fallbackMovement || filtered[0] || null;

  const handleSelect = (id) => {
    setFallbackId(id);
    onSelect?.(id);
  };

  const handleShowAtlas = (movement) => {
    if (!movement || !(movement.atlasElements?.length > 0)) return;
    onShowInAtlas?.({
      movement: {
        id: movement.id,
        ten: movement.ten,
        en: movement.en,
        khop: movement.khop,
        dai: movement.dai,
        ngan: movement.ngan,
      },
      elements: movement.atlasElements,
      name: movement.ten,
    });
  };

  const handleShowRole = (role) => {
    if (!role?.fma) return;
    onShowInAtlas?.({
      fma: role.fma,
      slug: role.slug || undefined,
      name: role.vi,
    });
  };

  const resetFilters = () => {
    setQuery('');
    setGroup('');
  };

  if (error) {
    return (
      <div
        role="alert"
        className="rounded-2xl border border-line bg-surface p-5 text-sm text-slate-700 dark:border-white/10 dark:text-slate-200 sm:p-6"
      >
        <p className="font-semibold text-slate-900 dark:text-white">
          Không tải được dữ liệu chuyển động cơ
        </p>
        <p className="mt-1 text-slate-600 dark:text-slate-300">
          {error.message || 'Vui lòng kiểm tra kết nối và thử lại.'}
        </p>
        <button
          type="button"
          className="btn-secondary mt-3"
          onClick={() => {
            setError(null);
            setLoading(true);
            setReloadKey((value) => value + 1);
          }}
        >
          Thử lại
        </button>
      </div>
    );
  }

  if (loading) {
    return (
      <div
        role="status"
        aria-live="polite"
        className="flex min-h-[16rem] items-center justify-center gap-2 rounded-2xl border border-line bg-surface p-6 text-sm text-slate-600 dark:border-white/10 dark:text-slate-300"
      >
        <Spinner className="h-4 w-4" />
        Đang tải dữ liệu chuyển động cơ…
      </div>
    );
  }

  if (!data || data.movements.length === 0) {
    return (
      <div className="rounded-2xl border border-line bg-surface p-4 dark:border-white/10 sm:p-5">
        <EmptyState
          title="Chưa có dữ liệu chuyển động cơ"
          note="Dữ liệu chuyển động cơ sẽ hiển thị tại đây khi sẵn sàng."
        />
      </div>
    );
  }

  const exerciseNames = data.exerciseNames || {};
  const lienKet = selected?.lienKet || {};
  const hasExercises = EXERCISE_GROUPS.some((entry) => uniqueIds(lienKet[entry.key]).length > 0);
  const canShowInAtlas = (selected?.atlasElements?.length || 0) > 0;
  const nguon = selected?.nguon || [];

  return (
    <section
      aria-label="Chuyển động cơ"
      className="grid gap-4 lg:grid-cols-[minmax(260px,320px)_1fr]"
    >
      <aside className="flex min-w-0 flex-col gap-3 rounded-2xl border border-line bg-surface p-4 dark:border-white/10">
        <div>
          <label htmlFor={searchId} className="sr-only">
            Tìm chuyển động cơ
          </label>
          <div className="relative">
            <Icon
              name="search"
              className="pointer-events-none absolute left-3 top-3 h-4 w-4 text-slate-500 dark:text-slate-400"
            />
            <input
              id={searchId}
              type="search"
              className="input w-full pl-9"
              placeholder="Tìm theo tên cơ, chuyển động, nhóm…"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              autoComplete="off"
            />
          </div>
        </div>

        <div role="group" aria-label="Lọc theo nhóm cơ" className="flex flex-wrap gap-1.5">
          <button
            type="button"
            aria-pressed={group === ''}
            onClick={() => setGroup('')}
            className={chipClass(group === '')}
          >
            Tất cả
          </button>
          {data.groups.map((entry) => (
            <button
              key={entry.nhom}
              type="button"
              aria-pressed={group === entry.nhom}
              onClick={() => setGroup(entry.nhom)}
              className={chipClass(group === entry.nhom)}
            >
              {entry.nhom}
            </button>
          ))}
        </div>

        <div className="min-w-0">
          <p className="mb-1.5 text-xs text-slate-500 dark:text-slate-400">
            {filtered.length} / {data.movements.length} chuyển động
          </p>
          {filtered.length === 0 ? (
            <EmptyState
              title="Không tìm thấy chuyển động phù hợp"
              note="Thử từ khóa khác hoặc bỏ lọc nhóm."
              action={
                <button type="button" className="btn-secondary btn-sm" onClick={resetFilters}>
                  Xóa bộ lọc
                </button>
              }
            />
          ) : (
            <div className="max-h-[24rem] space-y-3 overflow-y-auto pr-1 lg:max-h-[36rem]">
              {filteredGroups.map((entry) => (
                <div key={entry.nhom}>
                  <h3 className="px-1 text-[11px] font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
                    {entry.nhom}
                  </h3>
                  <ul className="mt-1 space-y-1">
                    {entry.movements.map((movement) => {
                      const isSelected = selected?.id === movement.id;
                      return (
                        <li key={movement.id}>
                          <button
                            type="button"
                            aria-current={isSelected ? 'true' : undefined}
                            onClick={() => handleSelect(movement.id)}
                            className={[
                              'block w-full rounded-xl border px-3 py-2 text-left transition',
                              isSelected
                                ? 'border-brand-500 bg-brand-50 dark:border-brand-400 dark:bg-brand-950/50'
                                : 'border-transparent hover:border-line hover:bg-surface-2/60 dark:hover:border-white/10 dark:hover:bg-white/[0.05]',
                            ].join(' ')}
                          >
                            <span className="flex items-start justify-between gap-2">
                              <span className="text-sm font-semibold text-slate-900 dark:text-white">
                                {movement.ten}
                              </span>
                              {isSelected && (
                                <span className="badge badge-pine shrink-0">Đang xem</span>
                              )}
                            </span>
                            {movement.en && (
                              <span
                                lang="en"
                                className="mt-0.5 block text-xs italic text-slate-500 dark:text-slate-400"
                              >
                                {movement.en}
                              </span>
                            )}
                            {movement.khop && (
                              <span className="mt-1 block text-xs text-slate-600 dark:text-slate-300">
                                {movement.khop}
                              </span>
                            )}
                          </button>
                        </li>
                      );
                    })}
                  </ul>
                </div>
              ))}
            </div>
          )}
        </div>
      </aside>

      <div className="min-w-0 rounded-2xl border border-line bg-surface p-4 dark:border-white/10 sm:p-5">
        {!selected ? (
          <EmptyState
            title="Chọn một chuyển động"
            note="Chọn một mục trong danh sách bên trái để xem chi tiết chuyển động, cơ tham gia và bài tập tham khảo."
          />
        ) : (
          <article className="space-y-5">
            <header className="flex flex-wrap items-start justify-between gap-3">
              <div className="min-w-0">
                <span className="badge bg-brand-50 text-brand-700 dark:bg-brand-950/60 dark:text-brand-200">
                  {selected.nhom}
                </span>
                <h2 className="mt-1.5 text-xl font-bold text-slate-900 dark:text-white">
                  {selected.ten}
                </h2>
                {selected.en && (
                  <p lang="en" className="mt-0.5 text-sm italic text-slate-500 dark:text-slate-400">
                    {selected.en}
                  </p>
                )}
              </div>
              <div className="flex max-w-xs flex-col items-start gap-2 sm:items-end">
                <div className="flex flex-wrap items-center gap-2 sm:justify-end">
                  <Link
                    to={`/movements?type=movement&id=${encodeURIComponent(selected.id)}`}
                    className="btn-primary btn-sm"
                  >
                    Xem mô phỏng 3D
                  </Link>
                  <button
                    type="button"
                    className="btn-secondary btn-sm disabled:cursor-not-allowed disabled:opacity-50"
                    disabled={!canShowInAtlas}
                    aria-describedby={canShowInAtlas ? undefined : atlasNoteId}
                    onClick={() => handleShowAtlas(selected)}
                  >
                    Xem trong Atlas
                  </button>
                </div>
                {!canShowInAtlas && (
                  <p
                    id={atlasNoteId}
                    className="text-xs text-slate-500 dark:text-slate-400 sm:text-right"
                  >
                    Cơ này chưa có trong model 3D của Exsmart.
                  </p>
                )}
              </div>
            </header>

            <dl className="grid gap-2.5 md:grid-cols-3">
              {MOVEMENT_FIELDS.filter((field) => Boolean(selected[field.key])).map((field) => (
                <div
                  key={field.key}
                  className="rounded-xl border border-line bg-surface-2/50 p-3 dark:border-white/10 dark:bg-white/[0.03]"
                >
                  <dt className="text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
                    {field.label}
                  </dt>
                  <dd className="mt-1 text-sm leading-relaxed text-slate-800 dark:text-slate-100">
                    {selected[field.key]}
                  </dd>
                </div>
              ))}
            </dl>

            {ROLE_GROUPS.map(({ key, title, dot }) => {
              const roles = selected[key] || [];
              if (!roles.length) return null;
              return (
                <div key={key}>
                  <h3 className="flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
                    <span aria-hidden="true" className={`h-2 w-2 rounded-full ${dot}`} />
                    {title}
                  </h3>
                  <div className="mt-2 flex flex-wrap gap-1.5">
                    {roles.map((role, index) => (
                      <RoleChip
                        key={`${role?.key || role?.vi || key}-${index}`}
                        role={role}
                        onOpen={handleShowRole}
                      />
                    ))}
                  </div>
                </div>
              );
            })}

            {nguon.length > 0 && (
              <section aria-labelledby={sourceHeadingId}>
                <h3
                  id={sourceHeadingId}
                  className="text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400"
                >
                  Nguồn
                </h3>
                <ul className="mt-1.5 space-y-1 text-sm">
                  {nguon.map((item, index) => (
                    <li
                      key={`${item?.label || 'nguon'}-${index}`}
                      className="flex gap-1.5 text-slate-700 dark:text-slate-200"
                    >
                      <span aria-hidden="true" className="text-slate-400">
                        •
                      </span>
                      {item?.url ? (
                        <a
                          href={item.url}
                          target="_blank"
                          rel="noreferrer"
                          className="text-brand-700 underline underline-offset-2 hover:text-brand-800 dark:text-brand-300 dark:hover:text-brand-200"
                        >
                          {item.label || item.url}
                        </a>
                      ) : (
                        <span>{item?.label}</span>
                      )}
                    </li>
                  ))}
                </ul>
              </section>
            )}

            <section
              aria-labelledby={exercisesHeadingId}
              className="rounded-xl border border-line bg-surface-2/50 p-3.5 dark:border-white/10 dark:bg-white/[0.03] sm:p-4"
            >
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div>
                  <h3
                    id={exercisesHeadingId}
                    className="text-sm font-bold text-slate-900 dark:text-white"
                  >
                    Bài tập tham khảo
                  </h3>
                  <p className="mt-0.5 text-xs text-slate-500 dark:text-slate-400">
                    Danh sách tham khảo từ Anatomy for PT, tách riêng khỏi thư viện bài tập Exsmart.
                  </p>
                </div>
                <Link
                  to="/training?tab=exercises"
                  className="inline-flex items-center gap-1 text-xs font-semibold text-brand-700 underline underline-offset-2 hover:text-brand-800 dark:text-brand-300 dark:hover:text-brand-200"
                >
                  Mở thư viện bài tập
                  <span aria-hidden="true">↗</span>
                </Link>
              </div>
              {hasExercises ? (
                <div className="mt-3 grid gap-3 sm:grid-cols-3">
                  {EXERCISE_GROUPS.map(({ key, label }) => {
                    const ids = uniqueIds(lienKet[key]);
                    if (!ids.length) return null;
                    return (
                      <div key={key}>
                        <h4 className="text-xs font-semibold uppercase tracking-wide text-slate-500 dark:text-slate-400">
                          {label}
                        </h4>
                        <ul className="mt-1 space-y-1 text-sm text-slate-700 dark:text-slate-200">
                          {ids.map((id) => (
                            <li key={id} className="flex gap-1.5">
                              <span aria-hidden="true" className="text-slate-400">
                                •
                              </span>
                              <span>{exerciseNames[id] || id}</span>
                            </li>
                          ))}
                        </ul>
                      </div>
                    );
                  })}
                </div>
              ) : (
                <p className="mt-2 text-sm text-slate-500 dark:text-slate-400">
                  Chưa có bài tập tham khảo cho chuyển động này.
                </p>
              )}
            </section>

            <p className="border-t border-line pt-3 text-xs text-slate-500 dark:border-white/10 dark:text-slate-400">
              Dữ liệu chuyển động cơ tham chiếu Anatomy for PT.
            </p>
          </article>
        )}
      </div>
    </section>
  );
}
