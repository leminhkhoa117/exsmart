import { Suspense, lazy, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useQueries, useQuery, useQueryClient } from '@tanstack/react-query';
import clsx from 'clsx';
import { Alert, Icon, LoadingBlock, Spinner } from '../../../components/ui.jsx';
import { getCurriculum, getLesson, markLessonProgress } from '../../../api/curriculum.js';
import { getErrorMessage } from '../../../api/client.js';
import { FlowPage, FlowProbe } from './BookFlowPage.jsx';
import { EndPage, TocFlow, buildFlowElements } from './BookFlows.jsx';
import BookAiCompanion from './BookAiCompanion.jsx';
import { useBookQuizzes } from './BookQuiz.jsx';
import { bookMeta, buildBookUnits, resolveTargetUnitId } from './bookMeta.js';

const MuscleAtlasModal = lazy(() => import('../../../components/MuscleAtlasModal.jsx'));

const COVER_MS = 880;
const CLOSE_MS = 220;
const FLIP_MS = 560;

function clamp(value, min, max) {
  return Math.min(Math.max(value, min), Math.max(min, max));
}

function prefersReducedMotion() {
  return typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

/** Bóng đổ / độ tối của lá sách theo tiến độ lật p ∈ [0, 1]. */
function sampleShades(p) {
  const t = clamp(p, 0, 1);
  const front = t <= 0.5 ? Math.pow(t / 0.5, 1.5) * 0.46 : 0.46;
  const back = t <= 0.5 ? 0.42 : 0.42 * Math.max(0, 1 - (t - 0.5) / 0.5);
  const cast = Math.sin(Math.PI * t) * 0.8;
  return { front, back, cast };
}

/** Spread hiển thị phía sau lá lật trong lúc lật (trang bị lộ ra dưới lá). */
function duringFlipSpread(fromBase, dir, step) {
  if (step === 2) {
    return dir === 'next' ? [fromBase, fromBase + 3] : [fromBase - 2, fromBase + 1];
  }
  return [dir === 'next' ? fromBase + 1 : fromBase - 1, null];
}

function normalSpread(leftIdx, step) {
  return [leftIdx, step === 2 ? leftIdx + 1 : null];
}

function leafGeometry(dir, step) {
  if (step === 2) {
    return dir === 'next'
      ? { side: 'right', style: { left: '50%', width: '50%', transformOrigin: 'left center' } }
      : { side: 'left', style: { left: 0, width: '50%', transformOrigin: 'right center' } };
  }
  return dir === 'next'
    ? { side: 'single', style: { left: 0, width: '100%', transformOrigin: 'left center' } }
    : { side: 'single', style: { left: 0, width: '100%', transformOrigin: 'right center' } };
}

function CoverFront({ mod, modIndex, meta }) {
  // Lưu ý: backface-visibility: hidden bị Chrome bỏ qua nếu chính phần tử xoay có overflow: hidden,
  // nên phần bo/cắt nội dung phải nằm ở lớp con bên trong.
  return (
    <div className="book-leaf-face absolute inset-0">
      <div className="absolute inset-0 flex flex-col overflow-hidden rounded-r-md" style={{ backgroundColor: meta.color }}>
        {meta.cover ? (
          <>
            <img
              src={meta.cover}
              alt=""
              draggable="false"
              decoding="async"
              className="pointer-events-none absolute inset-0 h-full w-full select-none object-contain"
            />
            <div className="pointer-events-none absolute inset-y-0 left-0 w-9 bg-gradient-to-r from-black/35 via-black/10 to-transparent" aria-hidden="true" />
            <div className="pointer-events-none absolute inset-y-0 left-9 w-px bg-white/45" aria-hidden="true" />
            <div className="book-pages-edge pointer-events-none absolute inset-y-1.5 right-0 w-2.5 border-l border-black/25 bg-[#fffdf6]" aria-hidden="true" />
          </>
        ) : (
          <>
            <div className="absolute inset-y-0 left-0 w-9 bg-gradient-to-r from-black/35 via-black/10 to-transparent" aria-hidden="true" />
            <div className="absolute inset-y-0 left-9 w-px bg-white/45" aria-hidden="true" />
            <div className="book-pages-edge absolute inset-y-1.5 right-0 w-2.5 border-l border-black/25 bg-[#fffdf6]" aria-hidden="true" />
            <div className="relative flex h-full flex-col items-center justify-center px-7 text-center text-[#1e1d1b]">
              <p className="font-mono text-[10px] font-bold uppercase tracking-[0.22em] text-[#1e1d1b]/70">
                Tập {String(modIndex + 1).padStart(2, '0')} · {mod.en}
              </p>
              <span className="mt-5 grid h-16 w-16 place-items-center rounded-full border-2 border-[#1e1d1b] bg-[#fffdf6]">
                <Icon name={meta.icon} className="h-8 w-8" />
              </span>
              <p className="mt-5 max-w-[80%] font-display text-[25px] font-black uppercase leading-[1.12]">{mod.vi}</p>
              <p className="mt-4 font-mono text-[10px] font-bold uppercase tracking-[0.18em] text-[#1e1d1b]/70">Exsmart · Giáo trình</p>
            </div>
          </>
        )}
      </div>
    </div>
  );
}

function ShellOverlay({ onClose, children, label }) {
  return createPortal(
    <div className="fixed inset-0 z-50 flex items-center justify-center p-3 sm:p-4" role="presentation">
      <div className="absolute inset-0 bg-black/65 backdrop-blur-[3px] book-backdrop-in" aria-hidden="true" onClick={onClose} />
      <div
        role="dialog"
        aria-modal="true"
        aria-label={label}
        className="panel relative flex h-[min(60dvh,420px)] w-[min(560px,94vw)] flex-col items-center justify-center !p-0 book-pop-in"
      >
        <button type="button" className="btn-secondary absolute left-3 top-3 !h-8 !px-3 !text-xs" onClick={onClose}>
          <Icon name="close" className="h-3.5 w-3.5" />
          Đóng
        </button>
        {children}
      </div>
    </div>,
    document.body,
  );
}

export default function BookReader({ bookKey, slug, page: pageParam, focus = '', onNavigatePage, onOpenBook, onCloseBook }) {
  const curriculumQuery = useQuery({ queryKey: ['curriculum'], queryFn: getCurriculum });
  const modules = useMemo(() => curriculumQuery.data?.modules || [], [curriculumQuery.data]);

  const mod = useMemo(() => {
    if (slug) {
      const byLesson = modules.find((m) => m.chapters.some((c) => c.lessons.some((l) => l.slug === slug)));
      if (byLesson) return byLesson;
    }
    return modules.find((m) => m.key === bookKey) || null;
  }, [modules, slug, bookKey]);

  if (curriculumQuery.isLoading) {
    return (
      <ShellOverlay onClose={onCloseBook} label="Đang mở cuốn sách">
        <LoadingBlock label="Đang mở cuốn sách..." />
      </ShellOverlay>
    );
  }
  if (curriculumQuery.isError) {
    return (
      <ShellOverlay onClose={onCloseBook} label="Lỗi tải cuốn sách">
        <div className="w-full px-5">
          <Alert tone="danger">{getErrorMessage(curriculumQuery.error)}</Alert>
        </div>
      </ShellOverlay>
    );
  }
  if (!mod) {
    return (
      <ShellOverlay onClose={onCloseBook} label="Không tìm thấy cuốn sách">
        <div className="w-full px-5">
          <Alert tone="danger">Không tìm thấy cuốn sách này trong giáo trình.</Alert>
        </div>
      </ShellOverlay>
    );
  }
  const modIndex = modules.findIndex((m) => m.key === mod.key);
  const nextBook = modIndex >= 0 && modIndex < modules.length - 1 ? modules[modIndex + 1] : null;
  return (
    <BookView
      key={mod.key}
      mod={mod}
      modIndex={modIndex}
      nextBook={nextBook}
      initialSlug={slug}
      initialPage={pageParam}
      initialFocus={focus}
      onNavigatePage={onNavigatePage}
      onOpenBook={onOpenBook}
      onCloseBook={onCloseBook}
    />
  );
}

function BookView({ mod, modIndex, nextBook, initialSlug, initialPage, initialFocus, onNavigatePage, onOpenBook, onCloseBook }) {
  const queryClient = useQueryClient();
  const meta = bookMeta(mod.key);
  const reducedMotion = useMemo(() => prefersReducedMotion(), []);

  // ---------- Dữ liệu bài học của cuốn ----------
  const lessonSlugs = useMemo(() => mod.chapters.flatMap((c) => c.lessons.map((l) => l.slug)), [mod]);
  const detailQueries = useQueries({
    queries: lessonSlugs.map((item) => ({
      queryKey: ['curriculum-lesson', item, ''],
      queryFn: () => getLesson(item, ''),
      staleTime: 5 * 60 * 1000,
    })),
  });
  const detailKey = detailQueries.map((q) => (q.data ? '1' : '0') + ':' + (q.dataUpdatedAt || 0)).join('|');
  const detailsBySlug = useMemo(() => {
    const map = {};
    detailQueries.forEach((q) => {
      if (q.data?.lesson) map[q.data.lesson.slug] = q.data;
    });
    return map;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [detailKey, lessonSlugs]);
  const detailsReady = lessonSlugs.length > 0 && lessonSlugs.every((item) => Boolean(detailsBySlug[item]));
  const detailError = detailQueries.find((q) => q.error)?.error || null;

  // ---------- Kích thước & bố cục ----------
  const [viewport, setViewport] = useState(() => ({
    w: typeof window === 'undefined' ? 1440 : window.innerWidth,
    h: typeof window === 'undefined' ? 900 : window.innerHeight,
  }));
  useEffect(() => {
    const onResize = () => setViewport({ w: window.innerWidth, h: window.innerHeight });
    window.addEventListener('resize', onResize);
    window.addEventListener('orientationchange', onResize);
    return () => {
      window.removeEventListener('resize', onResize);
      window.removeEventListener('orientationchange', onResize);
    };
  }, []);

  const isMobile = viewport.w < 768;
  const step = isMobile ? 1 : 2;
  const panelW = isMobile
    ? viewport.w
    : Math.max(640, Math.min(viewport.w - 104, 1340, Math.round((viewport.h - 24) * 1.56)));
  const panelH = isMobile ? viewport.h : Math.min(viewport.h - 24, 930, Math.round(panelW / 1.52));

  const innerW = panelW - 4;
  const innerH = panelH - 4;
  const toolbarH = 44;
  const footerH = isMobile ? 48 : 44;
  const coverPadX = isMobile ? 0 : 10;
  const coverPadY = isMobile ? 0 : 8;
  const bookW = innerW - 2 * coverPadX;
  const bookH = innerH - toolbarH - footerH - 2 * coverPadY;
  // Trừ viền 2px mỗi cạnh của .book-stage để trang giấy vừa khít lòng sân khấu.
  const stageW = bookW - 4;
  const pageW = step === 2 ? Math.floor(stageW / 2) : stageW;
  const spreadW = pageW * step;
  const pageH = bookH - 4;
  const padX = isMobile ? 20 : clamp(Math.round(pageW * 0.085), 36, 56);
  const padTop = isMobile ? 42 : 50;
  const padBottom = isMobile ? 38 : 42;
  const flowW = pageW - 2 * padX;
  const flowH = pageH - padTop - padBottom;
  const dims = useMemo(
    () => ({ w: pageW, h: pageH, padX, padTop, padBottom, flowW, flowH }),
    [pageW, pageH, padX, padTop, padBottom, flowW, flowH],
  );
  const fabLeft = Math.min(viewport.w - 46, Math.round((viewport.w + panelW) / 2) - 2);

  // ---------- Units & trang ----------
  const units = useMemo(() => buildBookUnits(mod), [mod]);
  const unitById = useMemo(() => new Map(units.map((u) => [u.id, u])), [units]);

  const [initialUnitId] = useState(
    () => resolveTargetUnitId({ slug: initialSlug, pageParam: initialPage, focus: initialFocus }, unitById),
  );
  const derivedUnitId = resolveTargetUnitId({ slug: initialSlug, pageParam: initialPage, focus: initialFocus }, unitById);

  const [pageCounts, setPageCounts] = useState({});
  const [measuredKey, setMeasuredKey] = useState('');
  const currentProbeKey = mod.key + '|' + flowW + 'x' + flowH;
  const probeKeyRef = useRef(currentProbeKey);
  probeKeyRef.current = currentProbeKey;
  const needsProbe = detailsReady && measuredKey !== currentProbeKey;
  const probeDone = measuredKey !== '';

  const pages = useMemo(() => {
    const list = [];
    for (const unit of units) {
      const count = unit.static ? 1 : Math.max(1, pageCounts[unit.id] || 1);
      for (let slice = 0; slice < count; slice += 1) {
        list.push({ key: unit.id + '#' + slice, unitId: unit.id, slice, count, unit, index: list.length });
      }
    }
    return list;
  }, [units, pageCounts]);
  const pagesByKey = useMemo(() => new Map(pages.map((p) => [p.key, p])), [pages]);
  const unitFirstIndex = useMemo(() => {
    const map = new Map();
    for (const p of pages) {
      if (!map.has(p.unitId)) map.set(p.unitId, p.index);
    }
    return map;
  }, [pages]);

  // Cố tình KHÔNG bọc useCallback: setPageCounts cần là dispatch của lần render hiện tại
  // để React so eager state đúng (bọc useCallback([]) giữ dispatch của fiber cũ -> loop khi
  // layout effect báo lại cùng một số trang).
  const pageCountsRef = useRef(pageCounts);
  pageCountsRef.current = pageCounts;
  const handleFlowCount = (unitId, count) => {
    if (pageCountsRef.current[unitId] === count) return;
    setPageCounts((prev) => (prev[unitId] === count ? prev : { ...prev, [unitId]: count }));
  };
  const handleProbeMeasured = useCallback((counts) => {
    setPageCounts((prev) => {
      let changed = false;
      const next = { ...prev };
      for (const [id, c] of Object.entries(counts)) {
        if (next[id] !== c) {
          next[id] = c;
          changed = true;
        }
      }
      return changed ? next : prev;
    });
  }, []);
  const handleProbeSettled = useCallback(() => {
    setMeasuredKey(probeKeyRef.current);
  }, []);

  // ---------- Trạng thái lật trang ----------
  const [baseKey, setBaseKey] = useState(null);
  const [flip, setFlip] = useState(null);
  const [jump, setJump] = useState(null);
  const [closing, setClosing] = useState(false);
  const [aiOpen, setAiOpen] = useState(false);
  const [atlasMuscle, setAtlasMuscle] = useState('');
  const [coverPhase, setCoverPhase] = useState(initialUnitId === 'toc' && !reducedMotion ? 'pending' : 'done');

  const rawBaseIdx = baseKey != null && pagesByKey.has(baseKey) ? pagesByKey.get(baseKey).index : null;
  const fallbackIdx = useMemo(() => {
    const raw = unitFirstIndex.get(initialUnitId) ?? 0;
    return raw - (raw % step);
  }, [initialUnitId, unitFirstIndex, step]);
  const baseIdxRaw = rawBaseIdx != null ? rawBaseIdx : fallbackIdx;
  const baseIdx = baseIdxRaw - (baseIdxRaw % step);

  const baseIdxRef = useRef(baseIdx);
  const pagesRef = useRef(pages);
  const stepRef = useRef(step);
  const unitFirstIndexRef = useRef(unitFirstIndex);
  const unitByIdRef = useRef(unitById);
  const flipRef = useRef(null);
  const jumpRef = useRef(null);
  const animRef = useRef(null);
  const jumpAnimRef = useRef(null);
  const dragRef = useRef(null);
  const flipIdRef = useRef(0);
  const jumpIdRef = useRef(0);
  const suppressEdgeClickRef = useRef(false);
  const leafRef = useRef(null);
  const shadeFrontRef = useRef(null);
  const shadeBackRef = useRef(null);
  const castRef = useRef(null);
  const jumpSheetRef = useRef(null);
  const panelRef = useRef(null);
  const closingRef = useRef(false);
  const aiOpenRef = useRef(false);
  const reducedMotionRef = useRef(reducedMotion);
  const pageWRef = useRef(pageW);
  const modalKeyRef = useRef(mod.key);
  const navRef = useRef(onNavigatePage);
  const openBookRef = useRef(onOpenBook);
  const closeCbRef = useRef(onCloseBook);
  navRef.current = onNavigatePage;
  openBookRef.current = onOpenBook;
  closeCbRef.current = onCloseBook;
  pageWRef.current = pageW;
  stepRef.current = step;
  unitFirstIndexRef.current = unitFirstIndex;
  unitByIdRef.current = unitById;

  useLayoutEffect(() => {
    pagesRef.current = pages;
    if (!flipRef.current && !jumpRef.current) baseIdxRef.current = baseIdx;
  }, [pages, baseIdx]);

  // Đồng bộ URL với spread đang hiển thị (chỉ gọi sau khi đã chốt trang).
  const derivedUnitRef = useRef(derivedUnitId);
  derivedUnitRef.current = derivedUnitId;
  const urlUnitRef = useRef(derivedUnitId);
  const requestUrlUnit = useCallback((unitId) => {
    if (urlUnitRef.current === unitId) return;
    urlUnitRef.current = unitId;
    const unit = unitByIdRef.current.get(unitId);
    if (unit?.type === 'lesson') navRef.current({ book: modalKeyRef.current, lesson: unitId });
    else navRef.current({ book: modalKeyRef.current, page: unitId });
  }, []);

  // ---------- Hàm chốt / kết thúc chuyển động ----------
  const commitBaseIdx = useCallback((idx) => {
    const list = pagesRef.current;
    const clamped = clamp(idx, 0, Math.max(0, list.length - 1));
    baseIdxRef.current = clamped;
    setBaseKey(list[clamped]?.key ?? null);
  }, []);

  const commitFlip = useCallback(
    (info) => {
      if (flipRef.current?.id !== info.id) return;
      flipRef.current = null;
      animRef.current = null;
      dragRef.current = null;
      setFlip(null);
      commitBaseIdx(info.toBaseIdx);
    },
    [commitBaseIdx],
  );

  const finishFlipNow = useCallback(() => {
    const cur = flipRef.current;
    if (!cur) return;
    if (animRef.current) {
      const anim = animRef.current;
      animRef.current = null;
      anim.onfinish = null;
      anim.cancel();
    }
    if (cur.mode === 'drag') suppressEdgeClickRef.current = true;
    commitFlip(cur);
  }, [commitFlip]);

  const finishJumpNow = useCallback(() => {
    const cur = jumpRef.current;
    if (!cur) return;
    if (jumpAnimRef.current) {
      const anim = jumpAnimRef.current;
      jumpAnimRef.current = null;
      anim.onfinish = null;
      anim.cancel();
    }
    jumpRef.current = null;
    setJump(null);
    commitBaseIdx(cur.toBaseIdx);
  }, [commitBaseIdx]);

  // ---------- Bắt đầu lật / nhảy ----------
  const startFlipAnim = useCallback(
    (dir, toBaseIdx) => {
      if (jumpRef.current) finishJumpNow();
      if (flipRef.current) {
        if (flipRef.current.mode === 'drag') return;
        finishFlipNow();
      }
      const fromBaseIdx = baseIdxRef.current;
      if (toBaseIdx === fromBaseIdx) return;
      const info = { id: ++flipIdRef.current, dir, fromBaseIdx, toBaseIdx, mode: 'anim' };
      flipRef.current = info;
      setFlip(info);
    },
    [finishFlipNow, finishJumpNow],
  );

  const startJumpAnim = useCallback(
    (dir, toBaseIdx) => {
      if (flipRef.current) {
        if (flipRef.current.mode === 'drag') return;
        finishFlipNow();
      }
      if (jumpRef.current) finishJumpNow();
      const fromBaseIdx = baseIdxRef.current;
      if (toBaseIdx === fromBaseIdx) return;
      const info = {
        id: ++jumpIdRef.current,
        dir,
        fromBaseIdx,
        toBaseIdx,
        label: pagesRef.current[toBaseIdx]?.unit?.label || '',
      };
      jumpRef.current = info;
      setJump(info);
    },
    [finishFlipNow, finishJumpNow],
  );

  /** Đi tới spread có trang trái là targetLeftIdx (đã canh theo step). */
  const startNavigation = useCallback(
    (targetLeftIdx) => {
      if (flipRef.current?.mode === 'drag') return;
      const list = pagesRef.current;
      const st = stepRef.current;
      const maxLeft = Math.floor((list.length - 1) / st) * st;
      const target = clamp(targetLeftIdx - (targetLeftIdx % st), 0, maxLeft);
      if (jumpRef.current) {
        const pending = jumpRef.current.toBaseIdx;
        finishJumpNow();
        if (target === pending) return;
      }
      if (flipRef.current) {
        const pending = flipRef.current.toBaseIdx;
        finishFlipNow();
        if (target === pending) return;
      }
      const cur = baseIdxRef.current;
      if (target === cur) return;
      const dir = target > cur ? 'next' : 'prev';
      if (reducedMotionRef.current) {
        commitBaseIdx(target);
        return;
      }
      if (Math.abs(target - cur) === st) startFlipAnim(dir, target);
      else startJumpAnim(dir, target);
    },
    [commitBaseIdx, finishFlipNow, finishJumpNow, startFlipAnim, startJumpAnim],
  );

  const goAdjacent = useCallback(
    (dir) => {
      if (closingRef.current) return;
      const list = pagesRef.current;
      const st = stepRef.current;
      const maxLeft = Math.floor((list.length - 1) / st) * st;
      const active = flipRef.current;
      if (active?.mode === 'drag') return;
      const cur = active ? active.toBaseIdx : baseIdxRef.current;
      const target = cur + (dir === 'next' ? st : -st);
      if (target < 0 || target > maxLeft) {
        if (active) finishFlipNow();
        return;
      }
      startNavigation(target);
    },
    [finishFlipNow, startNavigation],
  );

  const goToUnit = useCallback(
    (unitId) => {
      if (closingRef.current) return;
      if (jumpRef.current) finishJumpNow();
      if (flipRef.current) {
        if (flipRef.current.mode === 'drag') return;
        finishFlipNow();
      }
      const raw = unitFirstIndexRef.current.get(unitId);
      if (raw == null) return;
      const st = stepRef.current;
      const cur = baseIdxRef.current;
      const target = raw - (raw % st);
      const visibleInSpread = raw === cur || (st === 2 && raw === cur + 1);
      if (visibleInSpread || target === cur) {
        requestUrlUnit(unitId);
        return;
      }
      startNavigation(target);
    },
    [finishFlipNow, finishJumpNow, requestUrlUnit, startNavigation],
  );

  // Nhớ spread gần nhất của từng unit để back/forward trở lại đúng chỗ cũ.
  const lastSpreadByUnitRef = useRef(new Map());
  useEffect(() => {
    const list = pagesRef.current;
    const cur = baseIdxRef.current;
    const st = stepRef.current;
    if (!list.length) return;
    const map = lastSpreadByUnitRef.current;
    if (list[cur]?.unitId) map.set(list[cur].unitId, cur);
    if (st === 2 && list[cur + 1]?.unitId) map.set(list[cur + 1].unitId, cur);
  }, [baseIdx, pageCounts]);

  // URL đổi unit (bấm link, back/forward): lật tới unit đích (ưu tiên spread đã xem gần nhất).
  const prevDerivedRef = useRef(derivedUnitId);
  useEffect(() => {
    if (prevDerivedRef.current === derivedUnitId) return;
    prevDerivedRef.current = derivedUnitId;
    const list = pagesRef.current;
    if (!list.length) return;
    const st = stepRef.current;
    const raw = unitFirstIndexRef.current.get(derivedUnitId) ?? 0;
    let target = raw - (raw % st);
    urlUnitRef.current = derivedUnitId;
    const active = flipRef.current || jumpRef.current;
    if (active && list[active.toBaseIdx]?.unitId === derivedUnitId) return;
    const cur = baseIdxRef.current;
    if (list[cur]?.unitId === derivedUnitId) return;
    if (st === 2 && list[cur + 1]?.unitId === derivedUnitId) return;
    const remembered = lastSpreadByUnitRef.current.get(derivedUnitId);
    if (remembered != null && remembered % st === 0) {
      const unitsIn = st === 2 ? [list[remembered]?.unitId, list[remembered + 1]?.unitId] : [list[remembered]?.unitId];
      if (unitsIn.includes(derivedUnitId)) target = remembered;
    }
    startNavigation(target);
  }, [derivedUnitId, startNavigation]);

  // Sau khi chốt trang (lật xong / nhảy xong): đẩy URL theo unit ở trang trái.
  // Chỉ gọi sau commit để không đan xen transition của router với animation lật.
  useEffect(() => {
    const list = pagesRef.current;
    if (!list.length) return;
    const st = stepRef.current;
    const cur = baseIdxRef.current;
    const visibleUnits = st === 2 ? [list[cur]?.unitId, list[cur + 1]?.unitId] : [list[cur]?.unitId];
    if (visibleUnits.includes(derivedUnitRef.current)) return;
    if (list[cur]?.unitId) requestUrlUnit(list[cur].unitId);
  }, [baseIdx, pageCounts, requestUrlUnit]);

  // ---------- Hiệu ứng lật lá sách (WAAPI, không re-render khi đang chạy) ----------
  const applyShades = useCallback((p) => {
    const s = sampleShades(p);
    if (shadeFrontRef.current) shadeFrontRef.current.style.opacity = String(s.front);
    if (shadeBackRef.current) shadeBackRef.current.style.opacity = String(s.back);
    if (castRef.current) castRef.current.style.opacity = String(s.cast);
  }, []);

  const animateShadesRange = useCallback((fromP, toP, duration, easing) => {
    const stops = [0, 0.12, 0.25, 0.38, 0.5, 0.62, 0.75, 0.88, 1].filter((s) => s > fromP && s < toP);
    const points = [fromP, ...stops, toP];
    const span = toP - fromP || 1;
    const offsets = points.map((p) => clamp((p - fromP) / span, 0, 1));
    const front = points.map((p) => sampleShades(p).front);
    const back = points.map((p) => sampleShades(p).back);
    const cast = points.map((p) => sampleShades(p).cast);
    const opts = { duration, easing, fill: 'forwards' };
    shadeFrontRef.current?.animate(front.map((v, i) => ({ opacity: v, offset: offsets[i] })), opts);
    shadeBackRef.current?.animate(back.map((v, i) => ({ opacity: v, offset: offsets[i] })), opts);
    castRef.current?.animate(cast.map((v, i) => ({ opacity: v, offset: offsets[i] })), opts);
  }, []);

  useLayoutEffect(() => {
    if (!flip) return undefined;
    const leaf = leafRef.current;
    if (!leaf) return undefined;
    const dirSign = flip.dir === 'next' ? -1 : 1;
    if (flip.mode === 'drag') {
      leaf.style.transform = 'rotateY(0deg)';
      applyShades(0);
      return undefined;
    }
    const duration = reducedMotion ? 1 : FLIP_MS;
    const easing = 'cubic-bezier(0.36, 0.05, 0.2, 1)';
    const anim = leaf.animate(
      [{ transform: 'rotateY(0deg)' }, { transform: 'rotateY(' + dirSign * 180 + 'deg)' }],
      { duration, easing, fill: 'forwards' },
    );
    animRef.current = anim;
    animateShadesRange(0, 1, duration, easing);
    anim.onfinish = () => {
      if (flipRef.current?.id === flip.id) commitFlip(flip);
    };
    return undefined;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [flip]);

  // Ảnh động "lật nhanh" khi nhảy xa (bấm mục lục/tới chương khác).
  useLayoutEffect(() => {
    if (!jump) return undefined;
    const sheet = jumpSheetRef.current;
    if (!sheet) return undefined;
    if (reducedMotionRef.current) {
      finishJumpNow();
      return undefined;
    }
    const sign = jump.dir === 'next' ? 1 : -1;
    let cancelled = false;
    const a1 = sheet.animate(
      [
        { opacity: 0, transform: 'translate3d(' + sign * 26 + 'px, 0, 0) scale(0.985)' },
        { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' },
      ],
      { duration: 170, easing: 'cubic-bezier(0.2, 0.7, 0.3, 1)', fill: 'forwards' },
    );
    jumpAnimRef.current = a1;
    a1.onfinish = () => {
      if (cancelled || jumpRef.current?.id !== jump.id) return;
      baseIdxRef.current = jump.toBaseIdx;
      setBaseKey(pagesRef.current[jump.toBaseIdx]?.key ?? null);
      const a2 = sheet.animate(
        [
          { opacity: 1, transform: 'translate3d(0, 0, 0) scale(1)' },
          { opacity: 0, transform: 'translate3d(' + sign * -18 + 'px, 0, 0) scale(0.99)' },
        ],
        { duration: 190, easing: 'cubic-bezier(0.4, 0, 0.7, 0.4)', fill: 'forwards' },
      );
      jumpAnimRef.current = a2;
      a2.onfinish = () => {
        if (cancelled || jumpRef.current?.id !== jump.id) return;
        jumpRef.current = null;
        jumpAnimRef.current = null;
        setJump(null);
      };
    };
    return () => {
      cancelled = true;
    };
  }, [jump, finishJumpNow]);

  // ---------- Kéo mép trang để lật theo tay (chỉ ghi style, không setState mỗi frame) ----------
  const beginDrag = (dir) => (event) => {
    if (closingRef.current || jumpRef.current || flipRef.current) return;
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    const list = pagesRef.current;
    const st = stepRef.current;
    const fromBase = baseIdxRef.current;
    const toBase = fromBase + (dir === 'next' ? st : -st);
    if (toBase < 0 || toBase >= list.length) return;
    event.preventDefault();
    try {
      event.currentTarget.setPointerCapture(event.pointerId);
    } catch {
      /* synthetic events */
    }
    suppressEdgeClickRef.current = false;
    const id = ++flipIdRef.current;
    const info = { id, dir, fromBaseIdx: fromBase, toBaseIdx: toBase, mode: 'drag' };
    dragRef.current = {
      id,
      dir,
      fromBase,
      toBase,
      startX: event.clientX,
      lastX: event.clientX,
      lastT: performance.now(),
      vel: 0,
      progress: 0,
      moved: false,
    };
    flipRef.current = info;
    setFlip(info);
  };

  const moveDrag = (event) => {
    const drag = dragRef.current;
    const leaf = leafRef.current;
    if (!drag || !leaf) return;
    const dx = event.clientX - drag.startX;
    const raw = drag.dir === 'next' ? -dx : dx;
    const progress = clamp(raw / (pageWRef.current * 0.88), 0, 1);
    const now = performance.now();
    drag.vel = (event.clientX - drag.lastX) / Math.max(1, now - drag.lastT);
    drag.lastX = event.clientX;
    drag.lastT = now;
    drag.progress = progress;
    if (progress > 0.02) drag.moved = true;
    const dirSign = drag.dir === 'next' ? -1 : 1;
    leaf.style.transform = 'rotateY(' + dirSign * 180 * progress + 'deg)';
    applyShades(progress);
  };

  const finalizeDrag = (complete) => {
    const drag = dragRef.current;
    dragRef.current = null;
    const info = flipRef.current;
    if (!drag || !info || info.id !== drag.id) return;
    const dirSign = drag.dir === 'next' ? -1 : 1;
    const fromP = drag.progress;
    const toP = complete ? 1 : 0;
    if (drag.moved) {
      suppressEdgeClickRef.current = true;
      window.setTimeout(() => {
        suppressEdgeClickRef.current = false;
      }, 350);
    }
    const remaining = Math.abs(toP - fromP);
    const leaf = leafRef.current;
    if (remaining < 0.015 || !leaf) {
      if (complete) {
        commitFlip(info);
      } else {
        flipRef.current = null;
        setFlip(null);
      }
      return;
    }
    const duration = Math.max(150, Math.round((complete ? 430 : 300) * remaining));
    const easing = complete ? 'cubic-bezier(0.25, 0.6, 0.25, 1)' : 'cubic-bezier(0.4, 0, 0.2, 1)';
    const anim = leaf.animate(
      [
        { transform: 'rotateY(' + dirSign * 180 * fromP + 'deg)' },
        { transform: 'rotateY(' + dirSign * 180 * toP + 'deg)' },
      ],
      { duration, easing, fill: 'forwards' },
    );
    animRef.current = anim;
    animateShadesRange(fromP, toP, duration, easing);
    anim.onfinish = () => {
      if (flipRef.current?.id !== info.id) return;
      if (complete) commitFlip(info);
      else {
        flipRef.current = null;
        animRef.current = null;
        setFlip(null);
      }
    };
  };

  const endDrag = () => {
    const drag = dragRef.current;
    if (!drag) return;
    const fast = drag.dir === 'next' ? drag.vel < -0.45 : drag.vel > 0.45;
    finalizeDrag(drag.progress > 0.3 || fast);
  };

  const cancelDrag = () => {
    if (dragRef.current) finalizeDrag(false);
  };

  const edgeClick = (dir) => () => {
    if (suppressEdgeClickRef.current) {
      suppressEdgeClickRef.current = false;
      return;
    }
    goAdjacent(dir);
  };

  // ---------- Đóng sách / phím tắt ----------
  const handleClose = useCallback(() => {
    if (closingRef.current) return;
    closingRef.current = true;
    setClosing(true);
    window.setTimeout(() => closeCbRef.current?.(), CLOSE_MS);
  }, []);
  const handleCloseRef = useRef(handleClose);
  handleCloseRef.current = handleClose;

  const atlasMuscleRef = useRef(atlasMuscle);
  atlasMuscleRef.current = atlasMuscle;
  const actionsRef = useRef({ next: () => {}, prev: () => {} });
  actionsRef.current = {
    next: () => goAdjacent('next'),
    prev: () => goAdjacent('prev'),
  };

  useEffect(() => {
    const previous = document.body.style.overflow;
    document.body.style.overflow = 'hidden';
    panelRef.current?.focus({ preventScroll: true });
    const onKey = (event) => {
      if (event.key === 'Escape') {
        if (aiOpenRef.current) return;
        if (atlasMuscleRef.current) return;
        handleCloseRef.current();
        return;
      }
      const target = event.target;
      const editable =
        target &&
        (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT' || target.isContentEditable);
      if (editable) return;
      if (event.key === 'ArrowRight') {
        event.preventDefault();
        actionsRef.current.next();
      } else if (event.key === 'ArrowLeft') {
        event.preventDefault();
        actionsRef.current.prev();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('keydown', onKey);
      document.body.style.overflow = previous;
    };
  }, []);

  // ---------- Mở bìa sách ----------
  useEffect(() => {
    if (coverPhase !== 'pending' || !detailsReady || !probeDone) return undefined;
    setCoverPhase('showing');
  }, [coverPhase, detailsReady, probeDone]);
  useEffect(() => {
    if (coverPhase !== 'showing') return undefined;
    const timer = window.setTimeout(() => setCoverPhase('done'), COVER_MS + 40);
    return () => window.clearTimeout(timer);
  }, [coverPhase]);

  // ---------- Quiz cuối chương / cuối cuốn + ngữ cảnh AI ----------
  const quizzes = useBookQuizzes(mod.key);
  const primaryLeaf = flip && flip.mode !== 'drag' ? null : pages[baseIdx + step - 1] || pages[baseIdx];
  const baseLeaf = pages[baseIdx];
  const baseUnitId = baseLeaf?.unitId || derivedUnitId;

  const continueUnitId = useMemo(() => {
    const lessons = mod.chapters.flatMap((c) => c.lessons);
    const pick = lessons.find((l) => l.status === 'reading') || lessons.find((l) => l.status !== 'completed') || lessons[0];
    return pick?.slug || '';
  }, [mod]);

  const openMuscle = useCallback((slug) => setAtlasMuscle(slug), []);
  const openBook = useCallback((key) => openBookRef.current?.(key), []);
  const closeBook = useCallback(() => handleCloseRef.current?.(), []);
  const ctx = useMemo(
    () => ({
      units,
      unitById,
      goToUnit,
      onOpenMuscle: openMuscle,
      openBook,
      closeBook,
      quizzes,
    }),
    [units, unitById, goToUnit, openMuscle, openBook, closeBook, quizzes],
  );

  // Flow của các unit chỉ dựng lại khi dữ liệu/quiz đổi — không dựng lại theo từng lần lật trang.
  const baseFlowsById = useMemo(
    () => (detailsReady ? buildFlowElements({ mod, modIndex, detailsBySlug, ctx, continueUnitId }) : new Map()),
    [detailsReady, mod, modIndex, detailsBySlug, ctx, continueUnitId],
  );
  // Riêng Mục lục cần highlight unit đang xem: tách khỏi memo chung để đổi highlight
  // không kéo theo việc tạo lại element của mọi bài học khác.
  const flowsById = useMemo(() => {
    if (!baseFlowsById.size) return baseFlowsById;
    const next = new Map(baseFlowsById);
    next.set('toc', <TocFlow key="toc" mod={mod} modIndex={modIndex} ctx={ctx} activeUnitId={baseUnitId} continueUnitId={continueUnitId} />);
    return next;
  }, [baseFlowsById, mod, modIndex, ctx, baseUnitId, continueUnitId]);

  // Đánh dấu "đang đọc" khi mở bài mới (một lần cho mỗi bài).
  const markedRef = useRef(new Set());
  useEffect(() => {
    if (!detailsReady) return;
    const unit = pagesRef.current[baseIdxRef.current]?.unit;
    if (unit?.type !== 'lesson') return;
    const slug = unit.lessonSlug;
    const detail = detailsBySlug[slug];
    const status = detail?.progress?.status || unit.lesson?.status;
    if (status !== 'new' || markedRef.current.has(slug)) return;
    markedRef.current.add(slug);
    markLessonProgress(slug, 'reading')
      .then(() => {
        queryClient.invalidateQueries({ queryKey: ['curriculum'] });
        queryClient.invalidateQueries({ queryKey: ['curriculum-lesson', slug, ''] });
      })
      .catch(() => markedRef.current.delete(slug));
  }, [baseIdx, pages, detailsReady, detailsBySlug, queryClient]);

  // Ngữ cảnh gửi kèm câu hỏi AI: ưu tiên trang đang đọc bên phải (nếu có).
  const aiContext = useMemo(() => {
    const leaf = primaryLeaf || baseLeaf;
    const unit = leaf?.unit;
    if (!unit || unit.type === 'toc') return { label: 'Mục lục · ' + mod.vi, lesson: '', chapter: null };
    if (unit.type === 'end') return { label: 'Hết cuốn · ' + mod.vi, lesson: '', chapter: null };
    if (unit.type === 'lesson') {
      return { label: 'Chương ' + unit.chapterNo + ' · ' + unit.label, lesson: unit.lessonSlug, chapter: unit.chapterNo };
    }
    if (unit.type === 'opener' || unit.type === 'review') {
      return { label: 'Chương ' + unit.chapterNo + ': ' + unit.chapter.title, lesson: '', chapter: unit.chapterNo };
    }
    return { label: 'Quiz cuối cuốn', lesson: '', chapter: null };
  }, [primaryLeaf, baseLeaf, mod.vi]);

  const onOpenChange = useCallback((value) => {
    aiOpenRef.current = value;
    setAiOpen(value);
  }, []);

  // ---------- Dựng trang ----------
  const renderFace = (leaf, side, keyPrefix = '') => {
    if (!leaf) return <div className="book-page book-paper" style={{ width: dims.w, height: dims.h }} aria-hidden="true" />;
    const unit = leaf.unit;
    if (unit.type === 'end') {
      return (
        <div key={keyPrefix + leaf.key} className="book-page book-paper" style={{ width: dims.w, height: dims.h }} data-side={side}>
          <div className="h-full" style={{ padding: isMobile ? '26px 22px' : '36px 46px' }}>
            <EndPage mod={mod} modIndex={modIndex} nextBook={nextBook} ctx={ctx} />
          </div>
        </div>
      );
    }
    return (
      <FlowPage
        key={keyPrefix + leaf.key}
        unitId={leaf.unitId}
        slice={leaf.slice}
        flow={flowsById.get(leaf.unitId)}
        dims={dims}
        side={side}
        runningHead={unit.runningHead}
        pageNumber={leaf.index + 1}
      />
    );
  };

  const renderBasePage = (leaf, side) => {
    if (!leaf) return <PlaceholderPage key={'placeholder-' + side} dims={dims} side={side} />;
    const unit = leaf.unit;
    if (unit.type === 'end') {
      return (
        <div key={leaf.key} className="book-page book-paper" style={{ width: dims.w, height: dims.h }} data-side={side} data-unit={unit.id}>
          <div className="h-full" style={{ padding: isMobile ? '26px 22px' : '36px 46px' }}>
            <EndPage mod={mod} modIndex={modIndex} nextBook={nextBook} ctx={ctx} />
          </div>
        </div>
      );
    }
    return (
      <FlowPage
        key={leaf.key}
        unitId={leaf.unitId}
        slice={leaf.slice}
        flow={flowsById.get(leaf.unitId)}
        dims={dims}
        side={side}
        runningHead={unit.runningHead}
        pageNumber={leaf.index + 1}
        onCount={handleFlowCount}
      />
    );
  };

  // Spread hiển thị (khi đang lật: lộ trang bên dưới lá; khi nghỉ: spread hiện tại).
  const flipActive = Boolean(flip);
  const spreadPair = flipActive ? duringFlipSpread(flip.fromBaseIdx, flip.dir, step) : normalSpread(baseIdx, step);
  const leftLeaf = pages[spreadPair[0]] || null;
  const rightLeaf = step === 2 && spreadPair[1] != null ? pages[spreadPair[1]] || null : null;
  const showRight = step === 2;

  // Khi đang lật/nhảy: chân trang & nhãn nút hiển thị theo spread ĐÍCH để không bị nhảy số giữa chừng.
  const pendingBaseIdx = flip && flip.mode !== 'drag' ? flip.toBaseIdx : jump ? jump.toBaseIdx : null;
  const navBaseIdx = clamp(pendingBaseIdx != null ? pendingBaseIdx : baseIdx, 0, Math.max(0, ((pages.length - 1) / step | 0) * step));
  const prevLeftIdx = navBaseIdx - step;
  const nextLeftIdx = navBaseIdx + step;
  const prevLeaf = prevLeftIdx >= 0 ? pages[prevLeftIdx] : null;
  const nextLeaf = nextLeftIdx < pages.length ? pages[nextLeftIdx] : null;
  const prevLabel = prevLeaf?.unit.label || '';
  const nextLabel = nextLeaf?.unit.label || '';

  // Lá đang lật: mặt trước / mặt sau + vị trí.
  let leafFaces = null;
  let leafBox = null;
  if (flip) {
    const frontIdx = flip.dir === 'next' ? flip.fromBaseIdx + step - 1 : flip.fromBaseIdx;
    const backIdx = flip.dir === 'next' ? flip.fromBaseIdx + step : flip.fromBaseIdx - 1;
    const geo = leafGeometry(flip.dir, step);
    leafBox = geo.style;
    leafFaces = {
      front: renderFace(pages[frontIdx] || null, geo.side, 'front' + flip.id + '#'),
      back: renderFace(
        pages[backIdx] || null,
        flip.dir === 'next' ? (step === 2 ? 'left' : 'single') : step === 2 ? 'right' : 'single',
        'back' + flip.id + '#',
      ),
    };
  }

  const totalPages = pages.length;
  const navLeftLeaf = pages[navBaseIdx] || null;
  const navRightLeaf = showRight ? pages[navBaseIdx + 1] || null : null;
  const shownRange = showRight && navRightLeaf ? navBaseIdx + 1 + '–' + (navBaseIdx + 2) : String(navBaseIdx + 1);
  const shownLabel = navLeftLeaf?.unit.label || '';
  const pct = Math.min(100, Math.round((navBaseIdx / Math.max(1, totalPages)) * 100));
  const isOnToc = baseUnitId === 'toc';
  const isOnQuiz = baseUnitId === 'quiz';
  const showPages = detailsReady && probeDone && flowsById.size > 0;

  return createPortal(
    <div className="fixed inset-0 z-50" role="presentation">
      <div
        className="absolute inset-0 bg-black/65 backdrop-blur-[3px] book-backdrop-in"
        aria-hidden="true"
        onMouseDown={handleClose}
      />
      <div
        className="pointer-events-none relative flex h-full w-full items-center justify-center"
        style={{ padding: isMobile ? 0 : 12 }}
      >
        <div
          ref={panelRef}
          tabIndex={-1}
          role="dialog"
          aria-modal="true"
          aria-label={'Cuốn sách ' + mod.vi}
          className={clsx('book-shell pointer-events-auto relative flex flex-col outline-none', closing ? 'book-pop-out' : 'book-pop-in')}
          style={{ width: panelW, height: panelH, backgroundColor: meta.color }}
          onMouseDown={(event) => event.stopPropagation()}
        >
          {/* Thanh công cụ mảnh */}
          <div className="book-toolbar" style={{ height: toolbarH }}>
            <div className="flex shrink-0 items-center gap-1.5">
              <button type="button" className="book-tool-btn" onClick={handleClose} aria-label="Đóng sách, về kệ">
                <Icon name="close" className="h-3.5 w-3.5" />
                <span className="hidden sm:inline">Đóng sách</span>
              </button>
              <button
                type="button"
                className={clsx('book-tool-btn', isOnToc && 'pointer-events-none opacity-45')}
                disabled={isOnToc}
                onClick={() => goToUnit('toc')}
                aria-label="Quay về mục lục"
              >
                <Icon name="notebook" className="h-3.5 w-3.5" />
                <span className="hidden sm:inline">Mục lục</span>
              </button>
            </div>
            <div className="mx-2 flex min-w-0 flex-1 items-center gap-2.5">
              <div className="min-w-0 flex-1">
                <p className="truncate font-display text-[13px] font-extrabold leading-tight text-slate-900 dark:text-white">
                  Tập {String(modIndex + 1).padStart(2, '0')} · {mod.vi}
                </p>
                <div className="mt-1 flex items-center gap-2">
                  <div className="book-progress !h-1.5 min-w-0 flex-1" aria-hidden="true">
                    <div style={{ width: Math.max(2, pct) + '%', backgroundColor: meta.color }} />
                  </div>
                  <span className="hidden shrink-0 font-mono text-[9.5px] font-semibold uppercase tracking-[0.08em] text-slate-500 dark:text-slate-400 md:inline">
                    {mod.completed}/{mod.lessonCount} bài · {pct}%
                  </span>
                </div>
              </div>
            </div>
            <button
              type="button"
              className={clsx('book-tool-btn book-tool-btn-accent', isOnQuiz && 'pointer-events-none opacity-45')}
              disabled={isOnQuiz}
              onClick={() => goToUnit('quiz')}
              aria-label="Tới quiz cuối cuốn"
            >
              <Icon name="cards" className="h-3.5 w-3.5" />
              <span className="hidden md:inline">Quiz cuối cuốn</span>
              <span className="md:hidden">Quiz</span>
            </button>
          </div>

          {/* Vùng sách (nền bìa màu + trang giấy) */}
          <div className="flex min-h-0 flex-1 items-center justify-center" style={{ padding: coverPadY + 'px ' + coverPadX + 'px' }}>
            {!detailsReady ? (
              <div
                className="book-stage-loading flex items-center justify-center"
                style={{ width: bookW, height: bookH }}
              >
                {detailError ? (
                  <div className="w-full max-w-md px-4">
                    <Alert tone="danger">{getErrorMessage(detailError)}</Alert>
                  </div>
                ) : (
                  <LoadingBlock label="Đang mở cuốn sách..." />
                )}
              </div>
            ) : (
              <div
                className={clsx(
                  'book-stage relative select-none',
                  coverPhase !== 'done' && 'is-covering',
                  flipActive && 'is-flipping',
                  jump && 'is-jumping',
                )}
                style={{ width: spreadW + 4, height: bookH }}
              >
                {showPages ? (
                  <>
                    <div
                      className="book-base absolute inset-0 flex justify-center"
                      style={{ perspective: showRight ? '3000px' : '2000px', perspectiveOrigin: '50% 50%' }}
                    >
                      <div className="relative overflow-hidden" style={{ width: pageW, height: pageH }}>
                        {leftLeaf ? (
                          renderBasePage(leftLeaf, showRight ? 'left' : 'single')
                        ) : (
                          <PlaceholderPage dims={dims} side={showRight ? 'left' : 'single'} />
                        )}
                        <div className="book-page-shade book-page-shade-left" aria-hidden="true" />
                      </div>
                      {showRight && (
                        <div className="relative overflow-hidden" style={{ width: pageW, height: pageH }}>
                          {rightLeaf ? renderBasePage(rightLeaf, 'right') : <PlaceholderPage dims={dims} side="right" />}
                          <div className="book-page-shade book-page-shade-right" aria-hidden="true" />
                        </div>
                      )}
                      {showRight && <div className="book-spine" aria-hidden="true" />}
                    </div>

                    {/* Bóng đổ của lá đang lật lên trang bên dưới */}
                    {flipActive && (
                      <div
                        ref={castRef}
                        className="book-leaf-cast pointer-events-none absolute inset-y-0 z-20"
                        style={{
                          opacity: 0,
                          ...(step === 2
                            ? flip.dir === 'next'
                              ? { left: '50%', width: '50%', background: 'linear-gradient(to right, rgba(0,0,0,.55), rgba(0,0,0,0) 62%)' }
                              : { left: 0, width: '50%', background: 'linear-gradient(to left, rgba(0,0,0,.55), rgba(0,0,0,0) 62%)' }
                            : flip.dir === 'next'
                              ? { left: 0, width: '100%', background: 'linear-gradient(to left, rgba(0,0,0,.5), rgba(0,0,0,0) 60%)' }
                              : { left: 0, width: '100%', background: 'linear-gradient(to right, rgba(0,0,0,.5), rgba(0,0,0,0) 60%)' }),
                        }}
                        aria-hidden="true"
                      />
                    )}

                    {/* Lá sách đang lật (2 mặt, xoay 3D quanh gáy) */}
                    {flip && leafFaces && (
                      <div
                        ref={leafRef}
                        key={'leaf-' + flip.id}
                        className="book-leaf-overlay pointer-events-none absolute inset-y-0 z-30"
                        style={{ ...leafBox, transformStyle: 'preserve-3d' }}
                        aria-hidden="true"
                      >
                        <div className="book-leaf-face absolute inset-0" inert="">
                          <div className="absolute inset-0 overflow-hidden bg-[#fffdf6] dark:bg-[#23201a]">
                            {leafFaces.front}
                            <div
                              ref={shadeFrontRef}
                              className={clsx(
                                'book-leaf-shade pointer-events-none absolute inset-0',
                                flip.dir === 'next' ? 'shade-from-left' : 'shade-from-right',
                              )}
                              style={{ opacity: 0 }}
                            />
                          </div>
                        </div>
                        <div className="book-leaf-face book-leaf-back absolute inset-0" inert="">
                          <div className="absolute inset-0 overflow-hidden bg-[#fffdf6] dark:bg-[#23201a]">
                            {leafFaces.back}
                            <div
                              ref={shadeBackRef}
                              className={clsx(
                                'book-leaf-shade pointer-events-none absolute inset-0',
                                flip.dir === 'next' ? 'shade-from-right' : 'shade-from-left',
                              )}
                              style={{ opacity: 0 }}
                            />
                          </div>
                        </div>
                      </div>
                    )}

                    {/* Tấm che khi lật nhanh tới trang xa */}
                    {jump && (
                      <div
                        ref={jumpSheetRef}
                        className="book-jump absolute inset-0 z-40 flex flex-col items-center justify-center px-8 text-center"
                        aria-hidden="true"
                      >
                        <span
                          className="grid h-12 w-12 place-items-center rounded-full border-2 border-[#1e1d1b] text-[#1e1d1b]"
                          style={{ backgroundColor: meta.color }}
                        >
                          <Icon name={meta.icon} className="h-5 w-5" />
                        </span>
                        <p className="mt-3 font-mono text-[10px] font-bold uppercase tracking-[0.18em] text-slate-500 dark:text-slate-400">
                          {mod.vi}
                        </p>
                        <p className="mt-1 max-w-[85%] font-display text-[22px] font-black leading-tight text-slate-900 dark:text-white">
                          {jump.label}
                        </p>
                      </div>
                    )}

                    {/* Bìa sách lật mở khi vào cuốn */}
                    {coverPhase !== 'done' && (
                      <div
                        className="book-cover-wrap pointer-events-none absolute inset-y-0 z-40"
                        style={step === 2 ? { left: '50%', width: '50%' } : { left: 0, width: '100%' }}
                        aria-hidden="true"
                      >
                        <div className="book-cover-fade absolute inset-0">
                          <div className="book-cover-leaf absolute inset-0">
                            <CoverFront mod={mod} modIndex={modIndex} meta={meta} />
                          <div
                            className="book-leaf-face book-leaf-back book-inside-cover absolute inset-0 flex flex-col items-center justify-center gap-2.5 px-8 text-center text-[#1e1d1b]"
                            style={{ backgroundColor: meta.soft }}
                          >
                            <span
                              className="grid h-12 w-12 place-items-center rounded-full border-2 border-[#1e1d1b]"
                              style={{ backgroundColor: meta.color }}
                            >
                              <Icon name={meta.icon} className="h-6 w-6" />
                            </span>
                            <p className="font-mono text-[10px] font-bold uppercase tracking-[0.18em] text-[#1e1d1b]/65">
                              Tập {String(modIndex + 1).padStart(2, '0')} · {mod.en}
                            </p>
                            <p className="max-w-[85%] font-display text-[24px] font-black uppercase leading-[1.12]">{mod.vi}</p>
                            <p className="font-mono text-[10px] font-bold uppercase tracking-[0.18em] text-[#1e1d1b]/55">
                              Exsmart · PT Academy
                            </p>
                          </div>
                          </div>
                        </div>
                      </div>
                    )}
                  </>
                ) : (
                  <div className="book-stage-loading flex items-center justify-center" style={{ width: bookW, height: bookH }}>
                    <span className="inline-flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400">
                      <Spinner className="h-4 w-4" /> Đang dàn trang sách...
                    </span>
                  </div>
                )}

                {/* Vùng kéo/lật ở hai mép sách */}
                {showPages && coverPhase === 'done' && prevLeaf && (
                  <button
                    type="button"
                    aria-label={'Trang trước: ' + prevLabel}
                    className="book-edge book-edge-prev"
                    onPointerDown={beginDrag('prev')}
                    onPointerMove={moveDrag}
                    onPointerUp={endDrag}
                    onPointerCancel={cancelDrag}
                    onClick={edgeClick('prev')}
                  >
                    <span className="book-edge-pill">
                      <Icon name="chevronRight" className="h-3.5 w-3.5 rotate-180" />
                    </span>
                  </button>
                )}
                {showPages && coverPhase === 'done' && nextLeaf && (
                  <button
                    type="button"
                    aria-label={'Trang sau: ' + nextLabel}
                    className="book-edge book-edge-next"
                    onPointerDown={beginDrag('next')}
                    onPointerMove={moveDrag}
                    onPointerUp={endDrag}
                    onPointerCancel={cancelDrag}
                    onClick={edgeClick('next')}
                  >
                    <span className="book-edge-pill">
                      <Icon name="chevronRight" className="h-3.5 w-3.5" />
                    </span>
                  </button>
                )}
              </div>
            )}
          </div>

          {/* Chân trang: điều hướng lật trang */}
          <div className="book-footer" style={{ height: footerH }}>
            {prevLeaf ? (
              <button type="button" className="book-nav-btn" onClick={() => goAdjacent('prev')} aria-label={'Trang trước: ' + prevLabel}>
                <Icon name="chevronRight" className="h-3.5 w-3.5 rotate-180" />
                <span className="hidden max-w-40 truncate lg:inline">{prevLabel}</span>
                <span className="lg:hidden">Trước</span>
              </button>
            ) : (
              <span className="book-nav-btn invisible" aria-hidden="true">
                Trước
              </span>
            )}
            <p className="min-w-0 flex-1 truncate text-center font-mono text-[10.5px] font-semibold uppercase tracking-[0.08em] text-slate-600 dark:text-slate-300">
              {showPages ? (
                <>
                  Trang {shownRange}/{totalPages}
                  <span className="hidden sm:inline"> · {shownLabel}</span>
                </>
              ) : (
                'Đang mở sách…'
              )}
            </p>
            {nextLeaf ? (
              <button type="button" className="book-nav-btn book-nav-btn-next" onClick={() => goAdjacent('next')} aria-label={'Trang sau: ' + nextLabel}>
                <span className="hidden max-w-40 truncate lg:inline">{nextLabel}</span>
                <span className="lg:hidden">Sau</span>
                <Icon name="chevronRight" className="h-3.5 w-3.5" />
              </button>
            ) : nextBook && showPages && !flipActive ? (
              <button
                type="button"
                className="book-nav-btn book-nav-btn-next"
                onClick={() => onOpenBook(nextBook.key)}
                aria-label={'Mở cuốn tiếp theo: ' + nextBook.vi}
              >
                <span className="hidden max-w-40 truncate lg:inline">Cuốn tiếp: {nextBook.vi}</span>
                <span className="lg:hidden">Cuốn tiếp</span>
                <Icon name="chevronRight" className="h-3.5 w-3.5" />
              </button>
            ) : (
              <button type="button" className="book-nav-btn book-nav-btn-next" onClick={handleClose}>
                <span>Đóng sách</span>
                <Icon name="check" className="h-3.5 w-3.5" />
              </button>
            )}
          </div>
        </div>
      </div>

      {detailsReady && (
        <BookAiCompanion
          mod={mod}
          modIndex={modIndex}
          open={aiOpen}
          onOpenChange={onOpenChange}
          context={aiContext}
          isMobile={isMobile}
          fabLeft={fabLeft}
        />
      )}
      {atlasMuscle && (
        <Suspense fallback={null}>
          <MuscleAtlasModal slug={atlasMuscle} onClose={() => setAtlasMuscle('')} />
        </Suspense>
      )}
      {needsProbe && <FlowProbe units={units} flows={flowsById} dims={dims} onMeasured={handleProbeMeasured} onSettled={handleProbeSettled} />}
    </div>,
    document.body,
  );
}

function PlaceholderPage({ dims, side }) {
  return (
    <div className="book-page book-paper flex items-center justify-center" style={{ width: dims.w, height: dims.h }} data-side={side}>
      <span className="font-mono text-[10px] font-bold uppercase tracking-[0.22em] text-slate-300 dark:text-slate-600">✦</span>
    </div>
  );
}
