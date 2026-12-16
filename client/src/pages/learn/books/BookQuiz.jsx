import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import clsx from 'clsx';
import { Alert, Icon, Spinner } from '../../../components/ui.jsx';
import BookMarkdown from './BookMarkdown.jsx';
import { generateModuleQuizAi } from '../../../api/curriculum.js';
import { getErrorMessage } from '../../../api/client.js';

const EMPTY_SCOPE = {
  count: 5,
  quiz: null,
  sourceTitle: '',
  answers: {},
  submitted: false,
  pending: false,
  error: null,
};

/**
 * Trạng thái quiz AI của các phạm vi trong một cuốn (từng chương + cuối cuốn).
 * Đặt ở BookView (ngoài các trang đang hiển thị) để lật trang đi rồi quay lại
 * không mất đề đã tạo, đáp án đã chọn hay kết quả đã chấm.
 */
export function useBookQuizzes(moduleKey) {
  const [scopes, setScopes] = useState({});
  const scopesRef = useRef(scopes);
  scopesRef.current = scopes;
  const aliveRef = useRef(true);
  useEffect(() => {
    aliveRef.current = true;
    return () => {
      aliveRef.current = false;
    };
  }, []);

  const patch = useCallback((key, updater) => {
    setScopes((prev) => {
      const cur = prev[key] || EMPTY_SCOPE;
      const next = typeof updater === 'function' ? updater(cur) : { ...cur, ...updater };
      return { ...prev, [key]: next };
    });
  }, []);

  const setCount = useCallback((key, count) => patch(key, { count }), [patch]);

  const generate = useCallback(
    async (key, chapter) => {
      const count = (scopesRef.current[key] || EMPTY_SCOPE).count;
      patch(key, { pending: true, error: null });
      try {
        const data = await generateModuleQuizAi(moduleKey, chapter ? { count, chapter } : { count });
        if (!aliveRef.current) return;
        patch(key, {
          quiz: data.quiz,
          sourceTitle: data.scopeTitle || '',
          answers: {},
          submitted: false,
          pending: false,
          error: null,
        });
      } catch (err) {
        if (!aliveRef.current) return;
        patch(key, (cur) => ({ ...cur, pending: false, error: getErrorMessage(err) }));
      }
    },
    [moduleKey, patch],
  );

  const select = useCallback(
    (key, qIndex, oIndex) =>
      patch(key, (cur) => {
        if (cur.submitted) return cur;
        return { ...cur, answers: { ...cur.answers, [qIndex]: oIndex } };
      }),
    [patch],
  );

  const submit = useCallback(
    (key) => patch(key, (cur) => (cur.quiz ? { ...cur, submitted: true } : cur)),
    [patch],
  );

  const reset = useCallback(
    (key) => patch(key, (cur) => ({ ...cur, answers: {}, submitted: false })),
    [patch],
  );

  return useMemo(() => ({ scopes, setCount, generate, select, submit, reset }), [scopes, setCount, generate, select, submit, reset]);
}

/**
 * Giao diện quiz AI trong sách. Mọi khối đều là phần tử cấp cao nhất có
 * `book-keep` để cột sách không cắt ngang câu hỏi; trạng thái do hook ở trên giữ.
 */
export function BookQuizView({
  scope: rawScope,
  accent,
  soft,
  title,
  kicker,
  description,
  hint,
  pendingLabel = 'AI đang đọc nội dung…',
  onCountChange,
  onGenerate,
  onSelect,
  onSubmit,
  onReset,
}) {
  const scope = rawScope || EMPTY_SCOPE;
  const { count, quiz, pending, error, answers, submitted, sourceTitle } = scope;

  if (!quiz?.questions?.length) {
    return (
      <div className="book-keep book-quiz-intro" style={{ borderColor: 'rgba(30,29,27,.28)' }}>
        <div className="flex items-start gap-3">
          <span className="book-disk shrink-0" style={{ backgroundColor: accent }}>
            <Icon name="cards" className="h-5 w-5" />
          </span>
          <div className="min-w-0">
            <p className="book-kicker">{kicker}</p>
            <h2 className="book-h2 mt-0.5">{title}</h2>
            <p className="book-text-muted mt-1.5 text-[13px] leading-relaxed">{description}</p>
          </div>
        </div>
        {error && (
          <Alert tone="danger" className="mt-3">
            {error}
          </Alert>
        )}
        <div className="mt-4 flex flex-wrap items-center gap-2">
          <div className="book-count-group" role="group" aria-label="Số câu hỏi">
            {[3, 5, 8].map((n) => (
              <button
                key={n}
                type="button"
                aria-pressed={count === n}
                disabled={pending}
                onClick={() => onCountChange(n)}
                className={clsx('book-count-pill', count === n && 'is-active')}
                style={count === n ? { backgroundColor: soft } : undefined}
              >
                {n} câu
              </button>
            ))}
          </div>
          <button type="button" className="btn-primary !h-8 !px-3.5 !text-[12.5px]" disabled={pending} onClick={() => onGenerate()}>
            {pending ? <Spinner className="h-3.5 w-3.5" /> : <Icon name="sparkles" className="h-3.5 w-3.5" />}
            {pending ? pendingLabel : 'Tạo quiz bằng AI'}
          </button>
        </div>
        <p className="book-text-muted mt-2.5 text-[11.5px] leading-relaxed">
          {pending ? 'Thường mất 15–40 giây. Bạn có thể lật trang đọc tiếp rồi quay lại — đề sẽ còn nguyên.' : hint}
        </p>
      </div>
    );
  }

  const questions = quiz.questions;
  const answeredCount = Object.keys(answers).length;
  const score = questions.reduce((total, q, i) => total + (answers[i] === q.correctIndex ? 1 : 0), 0);

  return (
    <>
      <div className="book-keep book-quiz-bar">
        <div className="min-w-0">
          <p className="book-kicker">Từ giáo trình{sourceTitle ? ' · ' + sourceTitle : ''}</p>
          <p className="mt-1 font-display text-[16px] font-extrabold leading-snug text-slate-900 dark:text-white">
            {questions.length} câu · đã trả lời {answeredCount}/{questions.length}
          </p>
        </div>
        {submitted && (
          <div className="book-quiz-score" style={{ backgroundColor: soft }}>
            <span>Điểm</span>
            <strong>
              {score}/{questions.length}
            </strong>
          </div>
        )}
      </div>

      {questions.map((question, qIndex) => {
        const selected = answers[qIndex];
        const correct = submitted && selected === question.correctIndex;
        const wrong = submitted && selected !== undefined && selected !== question.correctIndex;
        return (
          <div key={qIndex + '-' + question.question} className="book-keep book-question">
            <div className="flex items-start gap-2.5">
              <span className="book-qnum shrink-0" style={{ backgroundColor: accent }}>
                {qIndex + 1}
              </span>
              <BookMarkdown compact className="min-w-0 flex-1 text-[13.5px] font-semibold text-slate-800 dark:text-slate-100">
                {question.question}
              </BookMarkdown>
            </div>
            <div className="mt-2.5 grid gap-1.5">
              {question.options.map((option, oIndex) => {
                const isSelected = selected === oIndex;
                const isCorrect = submitted && oIndex === question.correctIndex;
                const isWrong = wrong && isSelected;
                return (
                  <button
                    key={oIndex + '-' + option}
                    type="button"
                    disabled={submitted}
                    onClick={() => onSelect(qIndex, oIndex)}
                    className={clsx(
                      'book-option',
                      isCorrect && 'is-correct',
                      isWrong && 'is-wrong',
                      !submitted && isSelected && 'is-selected',
                      submitted && 'is-locked',
                    )}
                  >
                    <span className="book-option-key">{String.fromCharCode(65 + oIndex)}</span>
                    <span className="min-w-0 flex-1 leading-relaxed">{option}</span>
                  </button>
                );
              })}
            </div>
            {submitted && (
              <div className={clsx('book-explain mt-2.5', correct ? 'is-correct' : 'is-wrong')}>
                <BookMarkdown compact>
                  {'**' + (correct ? 'Chính xác.' : selected === undefined ? 'Chưa trả lời.' : 'Chưa đúng.') + '** ' + (question.explanation || 'Không có giải thích.')}
                </BookMarkdown>
              </div>
            )}
          </div>
        );
      })}

      <div className="book-keep book-quiz-actions">
        {!submitted ? (
          <button type="button" className="btn-primary !h-8 !px-3.5 !text-[12.5px]" disabled={answeredCount < questions.length} onClick={() => onSubmit()}>
            Chấm điểm
          </button>
        ) : (
          <button type="button" className="btn-secondary !h-8 !px-3.5 !text-[12.5px]" onClick={() => onReset()}>
            <Icon name="refresh" className="h-3.5 w-3.5" />
            Làm lại
          </button>
        )}
        <button type="button" className="btn-ghost !h-8 !px-3 !text-[12.5px]" disabled={pending} onClick={() => onGenerate()}>
          {pending ? <Spinner className="h-3.5 w-3.5" /> : <Icon name="refresh" className="h-3.5 w-3.5" />}
          {pending ? 'Đang tạo bộ khác…' : 'Tạo bộ câu hỏi khác'}
        </button>
        {!submitted && answeredCount < questions.length && (
          <span className="book-text-muted text-[11.5px]">Còn {questions.length - answeredCount} câu chưa trả lời.</span>
        )}
      </div>
      {error && (
        <Alert tone="danger" className="book-keep">
          {error}
        </Alert>
      )}
    </>
  );
}
