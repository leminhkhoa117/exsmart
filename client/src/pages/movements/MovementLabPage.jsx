import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { Link } from 'react-router-dom';
import { Icon } from '../../components/ui.jsx';
import { movementColors } from './movementColors.js';
import {
  exerciseRoleName,
  loadMovementLabData,
  normalizeSearchText,
  rolesForItem,
} from './movementLabData.js';
import './movement-lab.css';

const ROLES = [
  ['chinh', 'Cơ chính', movementColors.chinh],
  ['phu', 'Cơ phụ', movementColors.phu],
  ['doi', 'Đối kháng'],
  ['on', 'Ổn định'],
];

const RELATED = [
  ['baiChinh', 'Bài chính'],
  ['baiPhu', 'Bài phụ'],
  ['baiDoiOn', 'Đối kháng / ổn định'],
];

function roleName(role, names) {
  if (typeof role === 'string') return exerciseRoleName(names, role);
  return [...new Set([role.vi || role.key, role.exsmartVi].filter(Boolean))].join(' · ');
}

function groupName(item) {
  return typeof item.nhom === 'string'
    ? item.nhom
    : [item.nhom?.cd, item.nhom?.nh].filter(Boolean).join(' · ');
}

function Notice({ error, retry, children }) {
  return (
    <div className="mlab-notice" role={error ? 'alert' : 'status'}>
      {error || children}
      {error && (
        <button type="button" className="mlab-btn" onClick={retry}>
          Thử lại
        </button>
      )}
    </div>
  );
}

function Player({ kind, item, retry }) {
  const host = useRef(null);
  const [player, setPlayer] = useState(null);
  const [error, setError] = useState('');
  const [status, setStatus] = useState(null);

  useEffect(() => {
    let cancelled = false;
    let instance;
    const controller = new AbortController();
    const container = host.current;
    const motion = window.matchMedia?.('(prefers-reduced-motion: reduce)');
    const stop = () => {
      if (motion.matches) instance?.setPlaying(false);
    };
    const lost = () => {
      instance?.setPlaying(false);
      setError('Mất kết nối với bộ xử lý đồ họa.');
    };
    async function start() {
      try {
        const { createMovementPlayer } = await import('./engine/movementEngine.generated.js');
        if (cancelled) return;
        instance = await createMovementPlayer(container, {
          signal: controller.signal,
          onUpdate: (next) => {
            if (!cancelled) setStatus(next);
          },
        });
        if (cancelled) return instance.dispose();
        setPlayer(instance);
      } catch (err) {
        if (!cancelled) setError(err.message || 'Không mở được mô hình 3D.');
      }
    }
    motion?.addEventListener('change', stop);
    container.addEventListener('webglcontextlost', lost, true);
    start();
    return () => {
      cancelled = true;
      controller.abort();
      motion?.removeEventListener('change', stop);
      container.removeEventListener('webglcontextlost', lost, true);
      instance?.dispose();
    };
  }, []);

  const [selectionError, setSelectionError] = useState('');
  useLayoutEffect(() => {
    if (!player || error) return;
    try {
      player.select(item.id, {
        roles: rolesForItem(kind, item),
        play: !window.matchMedia?.('(prefers-reduced-motion: reduce)').matches,
      });
      setSelectionError('');
    } catch (err) {
      player.setPlaying(false);
      setSelectionError(err.message || 'Không phát được chuyển động này.');
    }
  }, [player, kind, item, error]);

  const ready = player && !error && !selectionError && status?.id === item.id;
  const playing = ready && status.playing;
  const progress = ready ? Math.round(status.progress * 1000) : 0;
  return (
    <>
      <div className="mlab-view">
        <div className="mlab-host" ref={host} />
        {ready && (
          <div className="mlab-legend">
            {ROLES.map(([key, label, color]) =>
              color && item[key]?.length ? (
                <span key={key}>
                  <span className="mlab-dot" style={{ backgroundColor: color }} />
                  {label}
                </span>
              ) : null,
            )}
          </div>
        )}
        {!ready && (
          <Notice error={error || selectionError} retry={retry}>
            Đang tải mô hình 3D…
          </Notice>
        )}
      </div>
      <fieldset className="mlab-controls" disabled={!ready} aria-label="Điều khiển mô phỏng">
        <div className="mlab-phase">
          <strong>{ready && status.phaseLabel}</strong>
          <span className="mlab-hint">Kéo để xoay · Cuộn để thu phóng</span>
          <span>{Math.round(progress / 10)}%</span>
        </div>
        <div className="mlab-row">
          <button
            type="button"
            className="mlab-btn mlab-play"
            aria-label={playing ? 'Tạm dừng' : 'Phát'}
            title={playing ? 'Tạm dừng' : 'Phát'}
            onClick={() => player.setPlaying(!playing)}
          >
            <svg viewBox="0 0 24 24" width="20" height="20" fill="currentColor" aria-hidden="true">
              <path d={playing ? 'M5 4h5v16H5zM14 4h5v16h-5z' : 'M6 3v18l15-9z'} />
            </svg>
          </button>
          <input
            type="range"
            min="0"
            max="1000"
            value={progress}
            aria-label="Tiến trình chuyển động"
            aria-valuetext={`${Math.round(progress / 10)}%`}
            onChange={(event) => {
              player.setPlaying(false);
              player.seek(Number(event.target.value) / 1000);
            }}
          />
          <select
            className="mlab-btn"
            aria-label="Tốc độ phát"
            value={ready ? status.speed : 1}
            onChange={(event) => player.setSpeed(Number(event.target.value))}
          >
            <option value="0.25">0,25×</option>
            <option value="0.5">0,5×</option>
            <option value="1">1×</option>
            <option value="1.5">1,5×</option>
          </select>
          <button type="button" className="mlab-btn" onClick={() => player.resetCamera()}>
            Góc chuẩn
          </button>
        </div>
      </fieldset>
    </>
  );
}

function Stage({ kind, item, collapsed, toggle }) {
  const stage = useRef(null);
  const [attempt, setAttempt] = useState(0);
  const [focus, setFocus] = useState(false);
  useEffect(() => {
    const sync = () => setFocus(document.fullscreenElement === stage.current);
    const escape = (event) => {
      if (event.key === 'Escape' && !document.fullscreenElement) setFocus(false);
    };
    document.addEventListener('fullscreenchange', sync);
    document.addEventListener('keydown', escape);
    return () => {
      document.removeEventListener('fullscreenchange', sync);
      document.removeEventListener('keydown', escape);
    };
  }, []);
  async function expand() {
    if (document.fullscreenElement === stage.current) return document.exitFullscreen();
    if (focus) return setFocus(false);
    try {
      await stage.current.requestFullscreen();
    } catch {
      // Mobile browsers and embedded documents can disallow native fullscreen.
      setFocus(true);
    }
  }
  const label = focus ? 'Thoát toàn màn hình' : 'Toàn màn hình';
  return (
    <section className="mlab-stage" ref={stage} data-focus={focus} aria-label="Mô phỏng 3D">
      <div className="mlab-head">
        <div>
          <h2>{item.ten}</h2>
          <small lang="en">{item.en}</small>
        </div>
        {!focus && (
          <button className="mlab-btn" type="button" aria-expanded={!collapsed} onClick={toggle}>
            {collapsed ? 'Mở bảng' : 'Ẩn bảng'}
          </button>
        )}
        <button
          className="mlab-btn"
          type="button"
          title={label}
          aria-label={label}
          onClick={expand}
        >
          <svg
            width="18"
            height="18"
            viewBox="0 0 24 24"
            stroke="currentColor"
            strokeWidth="2"
            fill="none"
            aria-hidden="true"
          >
            <path d={focus ? 'M4 4l16 16M4 20L20 4' : 'M3 9V3h6m6 0h6v6m0 6v6h-6m-6 0H3v-6'} />
          </svg>
        </button>
      </div>
      <Player key={attempt} item={item} kind={kind} retry={() => setAttempt(attempt + 1)} />
    </section>
  );
}

function Catalogue({ kind, data, item, select, hidden }) {
  const [query, setQuery] = useState('');
  const [group, setGroup] = useState('');
  const search = normalizeSearchText(query);
  const groups = useMemo(
    () =>
      data[kind].groups.map(({ nhom, items, movements }) => ({
        nhom,
        rows: (items || movements).map((entry) => ({
          entry,
          text: normalizeSearchText(
            [
              entry.ten,
              entry.en,
              entry.khop,
              entry.ghiChuCo,
              entry.coTinh?.length ? 'co tĩnh' : '',
              groupName(entry),
              ...ROLES.flatMap(([key]) =>
                (entry[key] || []).map((role) => roleName(role, data.exercise.muscleNames)),
              ),
            ].join(' '),
          ),
        })),
      })),
    [kind, data],
  );
  const results = groups
    .filter(({ nhom }) => !group || group === nhom)
    .map(({ nhom, rows }) => ({ nhom, rows: rows.filter(({ text }) => text.includes(search)) }))
    .filter(({ rows }) => rows.length);
  const count = results.reduce((total, entry) => total + entry.rows.length, 0);
  return (
    <div className="mlab-catalogue" hidden={hidden}>
      <label className="mlab-search">
        <Icon name="search" className="h-4 w-4" />
        <input
          type="search"
          aria-label="Tìm theo tên hoặc cơ tham gia"
          placeholder="Tìm theo tên hoặc cơ tham gia…"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
      </label>
      <div className="mlab-row">
        <select
          className="mlab-btn"
          aria-label="Lọc theo nhóm"
          value={group}
          onChange={(event) => setGroup(event.target.value)}
        >
          <option value="">Tất cả nhóm</option>
          {groups.map(({ nhom }) => (
            <option key={nhom}>{nhom}</option>
          ))}
        </select>
        <small role="status">
          {count} / {data[kind].byId.size}
        </small>
      </div>
      <div className="mlab-scroll" key={JSON.stringify([search, group])}>
        {!count && (
          <div className="mlab-notice">
            Không tìm thấy kết quả.
            <button
              className="mlab-btn"
              type="button"
              onClick={() => {
                setGroup('');
                setQuery('');
              }}
            >
              Xóa bộ lọc
            </button>
          </div>
        )}
        {results.map(({ nhom, rows }) => (
          <section key={nhom}>
            <h3>{nhom}</h3>
            {rows.map(({ entry }) => (
              <button
                type="button"
                key={entry.id}
                className="mlab-entry"
                aria-current={item.id === entry.id || undefined}
                onClick={() => select(entry.id)}
              >
                <strong>{entry.ten}</strong>
                <small lang="en">{entry.en}</small>
                {entry.khop && <small>{entry.khop}</small>}
              </button>
            ))}
          </section>
        ))}
      </div>
    </div>
  );
}

function Related({ kind, item, data, onSelect }) {
  const movement = kind === 'movement';
  const nextKind = movement ? 'exercise' : 'movement';
  const groups = movement
    ? RELATED.map(([key, label]) => [label, item.lienKet?.[key]])
    : [['', item.cd]];
  return (
    <section>
      <h3>{movement ? 'Bài tập tham khảo' : 'Chuyển động liên quan'}</h3>
      {!groups.some(([, ids]) => ids?.length) && <p>Chưa có liên kết.</p>}
      {groups.map(
        ([label, ids]) =>
          ids?.length > 0 && (
            <div key={label}>
              {label && <h4>{label}</h4>}
              {[...new Set(ids)].map((id) => {
                const target = data[nextKind].byId.get(id);
                return target ? (
                  <button
                    type="button"
                    key={id}
                    className="mlab-link"
                    onClick={() => onSelect(nextKind, id)}
                  >
                    {target.ten} <span aria-hidden="true">→</span>
                  </button>
                ) : (
                  <p key={id}>{data.movement.exerciseNames[id] || id}</p>
                );
              })}
            </div>
          ),
      )}
      {movement && <Link to="/training?tab=exercises">Mở thư viện bài tập Exsmart</Link>}
    </section>
  );
}

function Details({ kind, data, item, onSelect, onShowInAtlas, renderExerciseAction }) {
  const movement = kind === 'movement';
  return (
    <article className="mlab-scroll mlab-details">
      <h3>{item.ten}</h3>
      <small>{groupName(item)}</small>
      {movement ? (
        <>
          {item.atlasElements?.length ? (
            <button
              type="button"
              className="mlab-btn mlab-atlas"
              onClick={() =>
                onShowInAtlas({
                  movement: item,
                  elements: item.atlasElements,
                  fma: item.fma?.[0],
                  slug: item.slugs?.[0],
                  name: item.ten,
                })
              }
            >
              Xem trong Atlas ↗
            </button>
          ) : (
            <p>Cơ này chưa có trong Atlas 3D.</p>
          )}
          <dl>
            {[
              ['Chuyển động khớp', item.khop],
              ['Cơ dài nhất', item.dai],
              ['Cơ ngắn nhất', item.ngan],
            ].map(
              ([label, value]) =>
                value && (
                  <div key={label}>
                    <dt>{label}</dt>
                    <dd>{value}</dd>
                  </div>
                ),
            )}
          </dl>
        </>
      ) : (
        <>
          {renderExerciseAction?.(item)}
          {[
            ['lam', 'Cách thực hiện'],
            ['nhac', 'Lưu ý'],
            ['loi', 'Lỗi thường gặp'],
          ].map(([key, label]) => {
            const List = key === 'lam' ? 'ol' : 'ul';
            return (
              item[key]?.length > 0 && (
                <section key={key}>
                  <h3>{label}</h3>
                  <List>
                    {item[key].map((text, index) => (
                      <li key={index}>{text}</li>
                    ))}
                  </List>
                </section>
              )
            );
          })}
          {item.dung && (
            <p className="mlab-stop">
              <strong>Dừng khi: </strong>
              {item.dung}
            </p>
          )}
        </>
      )}
      <section>
        <h3>Cơ tham gia</h3>
        {item.ghiChuCo && <p>{item.ghiChuCo}</p>}
        {!ROLES.some(([key]) => item[key]?.length) && <p>Chưa có dữ liệu vai trò cơ.</p>}
        {ROLES.map(
          ([key, label, color]) =>
            item[key]?.length > 0 && (
              <div key={key}>
                <h4>
                  {color && (
                    <span
                      aria-hidden="true"
                      className="mlab-dot"
                      style={{ backgroundColor: color }}
                    />
                  )}
                  {label}
                </h4>
                {item[key].map((role, index) => {
                  const name = roleName(role, data.exercise.muscleNames);
                  return role.fma ? (
                    <button
                      type="button"
                      className="mlab-link"
                      key={index}
                      aria-label={`Xem ${name} trong Atlas 3D`}
                      onClick={() =>
                        onShowInAtlas({ fma: role.fma, slug: role.slug, name: role.vi })
                      }
                    >
                      {name} <span aria-hidden="true">↗</span>
                    </button>
                  ) : (
                    <p key={index}>
                      {name}
                      {item.coTinh?.includes(role) && <strong> · co tĩnh</strong>}
                    </p>
                  );
                })}
              </div>
            ),
        )}
      </section>
      {item.nguon?.length > 0 && (
        <section>
          <h3>Nguồn</h3>
          {item.nguon.map(({ label, url }, index) =>
            url ? (
              <a key={index} href={url} target="_blank" rel="noreferrer">
                {label || url}
              </a>
            ) : (
              <p key={index}>{label}</p>
            ),
          )}
        </section>
      )}
      <Related {...{ kind, item, data, onSelect }} />
      <small>
        Mô phỏng: Anatomy for PT · Mô hình phái sinh từ Z-Anatomy và BodyParts3D.
        <a href="https://creativecommons.org/licenses/by-sa/4.0/" target="_blank" rel="noreferrer">
          Giấy phép mô hình CC BY-SA 4.0
        </a>
      </small>
    </article>
  );
}

function Sidebar({ kind, item, data, onSelect, collapsed, initialDetails, ...actions }) {
  const [details, setDetails] = useState(initialDetails);
  const detailButton = useRef(null);
  return (
    <aside
      hidden={collapsed}
      className="mlab-side"
      aria-label={kind === 'movement' ? 'Chuyển động cơ' : 'Bài tập'}
    >
      <div className="mlab-switch">
        <button type="button" aria-pressed={!details} onClick={() => setDetails(false)}>
          Danh sách
        </button>
        <button
          type="button"
          ref={detailButton}
          aria-pressed={details}
          onClick={() => setDetails(true)}
        >
          Chi tiết
        </button>
      </div>
      <Catalogue
        {...{ kind, item, data }}
        hidden={details}
        select={(id) => {
          onSelect(kind, id);
          setDetails(true);
          detailButton.current.focus({ preventScroll: true });
        }}
      />
      {details && <Details key={item.id} {...{ kind, item, data, onSelect }} {...actions} />}
    </aside>
  );
}

export default function MovementLabPage({
  kind,
  urlId,
  onSelect,
  onShowInAtlas,
  renderExerciseAction,
}) {
  const [data, setData] = useState(null);
  const [error, setError] = useState('');
  const [attempt, setAttempt] = useState(0);
  const [collapsed, setCollapsed] = useState(false);
  useEffect(() => {
    let cancelled = false;
    loadMovementLabData()
      .then((result) => {
        if (!cancelled) setData(result);
      })
      .catch((err) => {
        if (!cancelled) setError(err.message || 'Không tải được dữ liệu.');
      });
    return () => {
      cancelled = true;
    };
  }, [attempt]);
  const collection = data?.[kind];
  if (collection && urlId && !collection.byId.has(urlId)) {
    return (
      <div role="alert" className="py-8 text-center">
        <p>Không tìm thấy {kind === 'movement' ? 'chuyển động' : 'bài tập'} này.</p>
        <button type="button" className="btn-secondary mt-3" onClick={() => onSelect(kind, '')}>
          Xem danh sách
        </button>
      </div>
    );
  }
  const item = collection?.byId.get(urlId) || collection?.byId.values().next().value;
  if (!item)
    return (
      <Notice
        error={error}
        retry={() => {
          setError('');
          setAttempt(attempt + 1);
        }}
      >
        {data ? 'Chưa có dữ liệu.' : 'Đang tải dữ liệu…'}
      </Notice>
    );
  return (
    <div className="mlab-container">
      <div className="mlab">
        <Stage {...{ kind, item, collapsed }} toggle={() => setCollapsed(!collapsed)} />
        <Sidebar
          key={kind}
          initialDetails={item.id === urlId}
          {...{ kind, item, data, collapsed, onSelect, onShowInAtlas, renderExerciseAction }}
        />
      </div>
    </div>
  );
}
