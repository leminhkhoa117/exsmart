import { useMemo, useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import clsx from 'clsx';
import { Icon } from '../../../components/ui.jsx';
import { MUSCLES } from '@shared/muscles/index.js';
import { HEALTH_CONDITIONS } from '@shared/health/conditions.js';
import { bookMeta } from './bookMeta.js';
import { BookQuizView } from './BookQuiz.jsx';

const CALC_TABS = {
  'hr-zones': 'hr',
  macro: 'calories',
  calories: 'calories',
  tdee: 'calories',
  bmr: 'calories',
  'one-rm': '1rm',
  'percent-1rm': '1rm',
  'navy-body-fat': 'body',
  lbm: 'body',
  ffmi: 'body',
  bmi: 'body',
};

const CALC_LABELS = {
  macro: 'Calo & macro',
  calories: 'Mục tiêu calo',
  tdee: 'TDEE',
  bmr: 'BMR',
  'hr-zones': 'Vùng nhịp tim',
  'one-rm': '1RM',
  'percent-1rm': '%1RM',
  'navy-body-fat': '% mỡ Navy',
  lbm: 'Khối cơ (LBM)',
  ffmi: 'FFMI',
  bmi: 'BMI',
};

function prettyName(slug = '') {
  const text = String(slug).replace(/-/g, ' ');
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** Gom toàn bộ "Kết nối với app" của các bài trong chương (không trùng lặp). */
function aggregateConnections(chapter, detailsBySlug) {
  const muscles = new Set();
  const exercises = new Set();
  const calculators = new Set();
  const conditions = new Set();
  const evidence = new Map();
  for (const item of chapter.lessons) {
    const detail = detailsBySlug[item.slug];
    if (!detail?.lesson) continue;
    const related = detail.lesson.related || {};
    (related.muscles || []).forEach((slug) => muscles.add(slug));
    (related.exercises || []).forEach((slug) => exercises.add(slug));
    (related.calculators || []).forEach((key) => calculators.add(key));
    (related.conditions || []).forEach((key) => conditions.add(key));
    (detail.evidence || []).forEach((ref) => evidence.set(ref.id, ref));
  }
  return {
    muscles: [...muscles],
    exercises: [...exercises],
    calculators: [...calculators],
    conditions: [...conditions],
    evidence: [...evidence.values()],
  };
}

function ConnectionsBlock({ chapter, detailsBySlug, ctx, meta }) {
  const navigate = useNavigate();
  const [openCondition, setOpenCondition] = useState('');
  const links = useMemo(() => aggregateConnections(chapter, detailsBySlug), [chapter, detailsBySlug]);
  const hasAny =
    links.muscles.length ||
    links.exercises.length ||
    links.calculators.length ||
    links.conditions.length ||
    links.evidence.length;

  return (
    <>
      <div className="book-keep book-connect-head">
        <div className="flex items-center gap-2.5">
          <span className="book-disk-sm shrink-0" style={{ backgroundColor: meta.color }}>
            <Icon name="layers" className="h-4 w-4" />
          </span>
          <h2 className="book-h2">Kết nối với app</h2>
        </div>
        <p className="book-text-muted mt-1.5 text-[12.5px] leading-relaxed">
          Gom từ cả {chapter.lessons.length} bài trong chương: cơ để xem mô hình 3D, bài tập, máy tính và bằng chứng liên quan — bấm để mở ngay.
        </p>
      </div>

      {!hasAny && (
        <p className="book-keep book-text-muted text-[12.5px]">Chương này chưa có liên kết nào tới công cụ trong app.</p>
      )}

      {links.muscles.length > 0 && (
        <div className="book-keep book-connect-group">
          <p className="book-group-label">Xem cơ trong mô hình 3D ({links.muscles.length})</p>
          <div className="flex flex-wrap gap-1.5">
            {links.muscles.map((slug) => {
              const muscle = MUSCLES[slug];
              return (
                <button
                  key={slug}
                  type="button"
                  onClick={() => ctx.onOpenMuscle(slug)}
                  className="book-chip"
                >
                  <Icon name="body" className="h-3.5 w-3.5 shrink-0 opacity-70" />
                  {muscle ? `${muscle.vi} (${muscle.en})` : slug}
                </button>
              );
            })}
          </div>
        </div>
      )}

      {links.exercises.length > 0 && (
        <div className="book-keep book-connect-group">
          <p className="book-group-label">Bài tập liên quan ({links.exercises.length})</p>
          <div className="flex flex-wrap gap-1.5">
            {links.exercises.map((slug) => (
              <Link
                key={slug}
                to="/training?tab=library"
                className="book-chip"
              >
                <Icon name="dumbbell" className="h-3.5 w-3.5 shrink-0 opacity-70" />
                {prettyName(slug)}
              </Link>
            ))}
          </div>
        </div>
      )}

      {links.calculators.length > 0 && (
        <div className="book-keep book-connect-group">
          <p className="book-group-label">Máy tính áp dụng ngay ({links.calculators.length})</p>
          <div className="flex flex-wrap gap-1.5">
            {links.calculators.map((key) => (
              <button
                key={key}
                type="button"
                onClick={() => navigate(`/calculators?tab=${CALC_TABS[key] || '1rm'}`)}
                className="book-chip"
              >
                <Icon name="calculator" className="h-3.5 w-3.5 shrink-0 opacity-70" />
                {CALC_LABELS[key] || key}
              </button>
            ))}
          </div>
        </div>
      )}

      {links.conditions.length > 0 && (
        <div className="book-keep book-connect-group">
          <p className="book-group-label">
            Bệnh nền / chấn thương liên quan ({links.conditions.length}) — bấm để xem lưu ý
          </p>
          <div className="flex flex-wrap gap-1.5">
            {links.conditions.map((key) => {
              const condition = HEALTH_CONDITIONS.find((c) => c.key === key);
              if (!condition) return null;
              const active = openCondition === key;
              return (
                <button
                  key={key}
                  type="button"
                  aria-expanded={active}
                  onClick={() => setOpenCondition(active ? '' : key)}
                  className={clsx('book-chip', active && 'is-active')}
                >
                  <Icon name="info" className="h-3.5 w-3.5 shrink-0 opacity-70" />
                  {condition.vi}
                </button>
              );
            })}
          </div>
          {(() => {
            const condition = HEALTH_CONDITIONS.find((c) => c.key === openCondition);
            if (!condition) return null;
            return (
              <div className="book-condition-note" role="note">
                <strong className="font-bold">{condition.vi}:</strong> {condition.rules}
              </div>
            );
          })()}
        </div>
      )}

      {links.evidence.length > 0 && (
        <div className="book-keep book-connect-group">
          <p className="book-group-label">Nghiên cứu trong thư viện bằng chứng ({links.evidence.length})</p>
          <div className="flex flex-wrap gap-1.5">
            {links.evidence.map((item) => (
              <a
                key={item.id}
                href={`https://doi.org/${item.doi}`}
                target="_blank"
                rel="noreferrer"
                className="book-chip"
              >
                <Icon name="external" className="h-3.5 w-3.5 shrink-0 opacity-70" />
                {item.id} · {item.journal} {item.year}
              </a>
            ))}
          </div>
        </div>
      )}

    </>
  );
}

/**
 * Cuối mỗi chương: quiz AI phạm vi chương + toàn bộ "Kết nối với app" của chương.
 * Cả hai nằm sau bài cuối cùng của chương thay vì lặp lại ở từng bài.
 */
export function ChapterReviewFlow({ mod, unit, detailsBySlug, ctx }) {
  const meta = bookMeta(mod.key);
  const chapter = unit.chapter;
  const total = chapter.lessons.length;
  const done = chapter.lessons.filter((l) => l.status === 'completed').length;
  const minutes = chapter.lessons.reduce((sum, l) => sum + (l.minutes || 0), 0);
  const percent = total ? Math.round((done / total) * 100) : 0;
  const scopeKey = 'review-' + chapter.no;
  const hasQuiz = Boolean(ctx.quizzes.scopes[scopeKey]?.quiz?.questions?.length);

  return (
    <>
      <header className="book-keep book-review-head">
        <p className="book-kicker">
          Cuối chương {chapter.no} · {mod.vi}
        </p>
        <h1 className="book-title mt-2">{chapter.title}</h1>
        <p className="book-lede mt-2.5">
          Chốt lại {total} bài của chương bằng một bộ quiz AI ngắn, rồi nối kiến thức sang các công cụ trong app.
        </p>
        <div className="mt-3.5 max-w-sm">
          <div
            className="book-progress"
            role="progressbar"
            aria-valuenow={percent}
            aria-label={`Tiến độ chương ${chapter.no}: ${percent}%`}
          >
            <div style={{ width: percent + '%', backgroundColor: meta.color }} />
          </div>
          <p className="book-text-muted mt-1.5 font-mono text-[10.5px] uppercase tracking-[0.1em]">
            {done}/{total} bài · {minutes} phút đọc · {percent}% chương
          </p>
        </div>
        <div className="book-rule mt-4" aria-hidden="true" />
      </header>

      {hasQuiz && <h2 className="book-keep book-h2 book-quiz-title">Quiz cuối chương {chapter.no}</h2>}
      <BookQuizView
        scope={ctx.quizzes.scopes[scopeKey]}
        accent={meta.color}
        soft={meta.soft}
        kicker="Kiểm tra cuối chương"
        title={'Quiz cuối chương ' + chapter.no}
        description={`AI tạo câu hỏi chỉ từ nội dung ${total} bài trong chương «${chapter.title}» — làm xong hãy lật lại đúng bài còn yếu.`}
        hint={`Câu hỏi chỉ lấy từ ${total} bài của chương này; đề được giữ nguyên khi bạn lật trang đi chỗ khác rồi quay lại.`}
        pendingLabel="AI đang đọc cả chương…"
        onCountChange={(n) => ctx.quizzes.setCount(scopeKey, n)}
        onGenerate={() => ctx.quizzes.generate(scopeKey, chapter.no)}
        onSelect={(q, o) => ctx.quizzes.select(scopeKey, q, o)}
        onSubmit={() => ctx.quizzes.submit(scopeKey)}
        onReset={() => ctx.quizzes.reset(scopeKey)}
      />

      <ConnectionsBlock chapter={chapter} detailsBySlug={detailsBySlug} ctx={ctx} meta={meta} />
    </>
  );
}

/** Trang cuối cuốn: quiz AI ôn toàn bộ cuốn (mọi chương). */
export function BookFinalQuizFlow({ mod, ctx }) {
  const meta = bookMeta(mod.key);
  const scopeKey = 'final';
  const hasQuiz = Boolean(ctx.quizzes.scopes[scopeKey]?.quiz?.questions?.length);

  return (
    <>
      <header className="book-keep book-final-head">
        <p className="book-kicker">Trang cuối cuốn · {mod.en}</p>
        <h1 className="book-title mt-2">Quiz cuối cuốn</h1>
        <p className="book-lede mt-2.5">
          AI tạo câu hỏi từ toàn bộ {mod.lessonCount} bài trong {mod.chapters.length} chương của cuốn «{mod.vi}». Làm xong hãy lật lại mục lục để ôn đúng phần còn yếu.
        </p>
        <div className="book-rule mt-4" aria-hidden="true" />
      </header>

      {hasQuiz && <h2 className="book-keep book-h2 book-quiz-title">Đề ôn toàn cuốn</h2>}
      <BookQuizView
        scope={ctx.quizzes.scopes[scopeKey]}
        accent={meta.color}
        soft={meta.soft}
        kicker="Ôn toàn cuốn"
        title="Tạo đề kiểm tra cuối cuốn"
        description={`Câu hỏi phủ đều ${mod.chapters.length} chương và ${mod.lessonCount} bài — chỉ dựa trên nội dung giáo trình của cuốn này.`}
        hint={`AI đọc toàn bộ ${mod.lessonCount} bài của cuốn để ra đề; đề được giữ nguyên khi bạn lật trang.`}
        pendingLabel="AI đang đọc cả cuốn…"
        onCountChange={(n) => ctx.quizzes.setCount(scopeKey, n)}
        onGenerate={() => ctx.quizzes.generate(scopeKey)}
        onSelect={(q, o) => ctx.quizzes.select(scopeKey, q, o)}
        onSubmit={() => ctx.quizzes.submit(scopeKey)}
        onReset={() => ctx.quizzes.reset(scopeKey)}
      />
    </>
  );
}
