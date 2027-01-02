import { startTransition, useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import clsx from 'clsx';

/** Số cột (trang) của một dòng nội dung dựa trên bề rộng tràn của cột CSS. */
export function countColumns(el, width) {
  if (!el || !width) return 1;
  return Math.max(1, Math.round(el.scrollWidth / width));
}

/**
 * Theo dõi số trang của một flow đang hiển thị: đo lại sau mỗi lần render,
 * khi ảnh tải xong, khi font đổi metric hoặc khi nội dung con đổi kích thước.
 */
function useFlowCount(flowRef, width, onCount) {
  const onCountRef = useRef(onCount);
  onCountRef.current = onCount;

  const report = useCallback(() => {
    const el = flowRef.current;
    if (!el || !width) return;
    onCountRef.current?.(countColumns(el, width), el);
  }, [flowRef, width]);

  useLayoutEffect(() => {
    report();
  });

  useEffect(() => {
    const el = flowRef.current;
    if (!el) return undefined;
    let raf = 0;
    const schedule = () => {
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(report);
    };
    const ro = new ResizeObserver(schedule);
    const observeChildren = () => {
      ro.disconnect();
      ro.observe(el);
      for (const child of el.children) ro.observe(child);
    };
    observeChildren();
    const mo = new MutationObserver(() => {
      observeChildren();
      schedule();
    });
    mo.observe(el, { childList: true, subtree: true, characterData: true });
    const onLoad = (event) => {
      if (event.target && event.target.tagName === 'IMG') schedule();
    };
    el.addEventListener('load', onLoad, true);
    document.fonts?.ready?.then(schedule).catch(() => {});
    schedule();
    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
      mo.disconnect();
      el.removeEventListener('load', onLoad, true);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [report]);
}

/**
 * Một trang nội dung chảy (flow): cắt nội dung thành các cột bằng CSS multicol
 * đúng kích thước trang và dịch tới cột `slice`. Không bao giờ cuộn dọc.
 */
export function FlowPage({
  unitId,
  slice = 0,
  flow,
  dims,
  side = 'single',
  runningHead = '',
  pageNumber = null,
  onCount,
  className,
  style,
}) {
  const flowRef = useRef(null);
  const handleCount = useCallback(
    (count) => {
      onCount?.(unitId, count);
    },
    [onCount, unitId],
  );
  useFlowCount(flowRef, dims.flowW, handleCount);
  const outer = side === 'left' || side === 'single';

  return (
    <div
      className={clsx('book-page book-paper', className)}
      style={{ width: dims.w, height: dims.h, '--pad-x': dims.padX + 'px', ...style }}
      data-unit={unitId}
      data-slice={slice}
      data-side={side}
    >
      {runningHead ? (
        <div className={clsx('book-running-head', outer ? 'is-left' : 'is-right')}>{runningHead}</div>
      ) : null}
      <div
        className="absolute overflow-hidden"
        style={{ left: dims.padX, top: dims.padTop, width: dims.flowW, height: dims.flowH }}
      >
        <div
          ref={flowRef}
          className="book-flow"
          style={{
            width: dims.flowW,
            height: dims.flowH,
            columnWidth: dims.flowW,
            columnGap: 0,
            transform: `translate3d(${-slice * dims.flowW}px, 0, 0)`,
          }}
        >
          {flow}
        </div>
      </div>
      {pageNumber != null ? (
        <div className={clsx('book-folio', outer ? 'is-left' : 'is-right')}>{pageNumber}</div>
      ) : null}
    </div>
  );
}

/**
 * Lớp đo ẩn: render mọi flow của cuốn ở đúng kích thước trang để biết mỗi unit
 * dài bao nhiêu trang trước khi dựng danh sách trang và bật lật trang.
 * Đo ngay lập tức rồi đo lại khi ảnh/font tải xong; chỉ báo "settled" khi
 * mọi ảnh đã có kích thước thật (hoặc hết thời gian chờ) để số trang khỏi nhảy.
 */
export function FlowProbe({ units, flows, dims, onMeasured, onSettled, progressive = false }) {
  const refs = useRef(new Map());
  // Let the browser paint between groups of large lesson trees. Keep the
  // final measurement atomic so page numbers never reflect a partial probe.
  const batchSize = 2;
  const [limit, setLimit] = useState(progressive ? batchSize : units.length);
  const complete = limit >= units.length;
  useEffect(() => {
    if (complete) return;
    const frame = requestAnimationFrame(() => startTransition(() => setLimit(n => n + batchSize)));
    return () => cancelAnimationFrame(frame);
  }, [complete, limit]);

  useLayoutEffect(() => {
    const start = progressive ? Math.max(0, limit - batchSize) : 0;
    for (const unit of units.slice(start, limit)) {
      refs.current.get(unit.id)?.querySelectorAll('img[loading="lazy"]').forEach(img => {
        img.loading = 'eager';
      });
    }
  }, [units, limit, progressive, flows]);

  useLayoutEffect(() => {
    if (!complete) return;
    const measure = () => {
      const counts = {};
      for (const unit of units) {
        if (unit.static) continue;
        const el = refs.current.get(unit.id);
        if (el) counts[unit.id] = countColumns(el, dims.flowW);
      }
      onMeasured(counts);
    };
    measure();
    const waiters = [];
    for (const el of refs.current.values()) {
      el.querySelectorAll('img').forEach((img) => {
        if (img.complete) return;
        waiters.push(
          new Promise((resolve) => {
            img.addEventListener('load', resolve, { once: true });
            img.addEventListener('error', resolve, { once: true });
          }),
        );
      });
    }
    let cancelled = false;
    let settled = false;
    let raf = 0;
    const again = () => {
      if (cancelled || settled) return;
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(measure);
    };
    for (const el of refs.current.values()) {
      el.addEventListener(
        'load',
        (event) => {
          if (event.target && event.target.tagName === 'IMG') again();
        },
        true,
      );
    }
    const settle = () => {
      if (settled || cancelled) return;
      settled = true;
      measure();
      onSettled?.();
    };
    Promise.all([Promise.all(waiters), document.fonts?.ready || Promise.resolve()]).then(settle);
    const fallback = window.setTimeout(settle, 700);
    return () => {
      cancelled = true;
      cancelAnimationFrame(raf);
      window.clearTimeout(fallback);
    };
  }, [complete, units, flows, dims.flowW, dims.flowH, onMeasured, onSettled]);

  return (
    <div className="book-probe" aria-hidden="true">
      {units.slice(0, limit).map((unit) =>
        unit.static ? null : (
          <div
            key={unit.id}
            ref={(el) => {
              if (el) refs.current.set(unit.id, el);
              else refs.current.delete(unit.id);
            }}
            className="book-flow book-probe-flow"
            style={{
              width: dims.flowW,
              height: dims.flowH,
              columnWidth: dims.flowW,
              columnGap: 0,
            }}
          >
            {flows.get(unit.id)}
          </div>
        ),
      )}
    </div>
  );
}
