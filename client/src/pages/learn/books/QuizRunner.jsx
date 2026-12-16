import { useEffect, useState } from 'react';
import clsx from 'clsx';
import { Card, Spinner } from '../../../components/ui.jsx';
import MarkdownText from '../../../components/MarkdownText.jsx';

/**
 * Bộ máy làm một bộ quiz AI {questions:[{question,options,correctIndex,explanation}]}:
 * chọn đáp án, chấm điểm, xem giải thích, làm lại / tạo bộ khác.
 * Dùng cho cả trang Quiz cuối cuốn trong sách lẫn tab Quiz.
 */
export default function QuizRunner({ quiz, sourceTitle = '', onRegenerate, regenerating = false }) {
  const [answers, setAnswers] = useState({});
  const [submitted, setSubmitted] = useState(false);

  useEffect(() => {
    setAnswers({});
    setSubmitted(false);
  }, [quiz]);

  const questions = quiz?.questions || [];
  const answeredCount = Object.keys(answers).length;
  const score = questions.reduce((total, q, i) => total + (answers[i] === q.correctIndex ? 1 : 0), 0);

  if (!questions.length) return null;

  return (
    <div className="space-y-4">
      <Card className="border-brand-200 bg-brand-50/50 dark:border-brand-900 dark:bg-brand-950/20">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <p className="font-mono text-[10px] font-bold uppercase tracking-[0.14em] text-slate-500 dark:text-slate-400">Từ giáo trình{sourceTitle ? ' · ' + sourceTitle : ''}</p>
            <h2 className="mt-1 font-display text-[20px] font-semibold text-slate-900 dark:text-white">{questions.length} câu · đã trả lời {answeredCount}/{questions.length}</h2>
          </div>
          {submitted && (
            <div className="rounded-lg bg-surface px-4 py-2 text-center shadow-sm">
              <p className="text-[11px] font-bold uppercase tracking-wide text-slate-500 dark:text-slate-400">Điểm</p>
              <p className="text-xl font-extrabold text-brand-600 dark:text-brand-300">{score}/{questions.length}</p>
            </div>
          )}
        </div>
      </Card>

      {questions.map((question, qIndex) => (
        <Card key={qIndex + '-' + question.question}>
          <div className="flex gap-3">
            <span className="grid h-7 w-7 shrink-0 place-items-center rounded-lg bg-brand-600 text-xs font-extrabold text-white">{qIndex + 1}</span>
            <MarkdownText className="text-sm font-semibold text-slate-800 dark:text-slate-100">{question.question}</MarkdownText>
          </div>
          <div className="mt-3 grid gap-2">
            {question.options.map((option, oIndex) => {
              const selected = answers[qIndex] === oIndex;
              const correct = submitted && oIndex === question.correctIndex;
              const wrong = submitted && selected && oIndex !== question.correctIndex;
              return (
                <button
                  key={oIndex + '-' + option}
                  type="button"
                  disabled={submitted}
                  onClick={() => setAnswers((prev) => ({ ...prev, [qIndex]: oIndex }))}
                  className={clsx('flex items-start gap-2.5 rounded-xl border px-3 py-2.5 text-left text-sm transition', correct ? 'border-emerald-300 bg-emerald-50 text-emerald-900 dark:border-emerald-800 dark:bg-emerald-950/40 dark:text-emerald-200' : wrong ? 'border-rose-300 bg-rose-50 text-rose-900 dark:border-rose-800 dark:bg-rose-950/40 dark:text-rose-200' : selected ? 'border-brand-400 bg-brand-50 text-brand-900 dark:border-brand-700 dark:bg-brand-950/40 dark:text-brand-100' : 'border-slate-200 text-slate-600 hover:border-brand-300 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-white/[0.04]', submitted && 'cursor-default')}
                >
                  <span className={clsx('grid h-5 w-5 shrink-0 place-items-center rounded-md text-[11px] font-extrabold', correct ? 'bg-emerald-600 text-white' : wrong ? 'bg-rose-600 text-white' : selected ? 'bg-brand-600 text-white' : 'bg-slate-200 text-slate-500 dark:bg-slate-700 dark:text-slate-300')}>
                    {String.fromCharCode(65 + oIndex)}
                  </span>
                  <span className="leading-relaxed">{option}</span>
                </button>
              );
            })}
          </div>
          {submitted && (
            <div className={clsx('mt-3 rounded-xl px-3 py-2.5 text-xs leading-relaxed', answers[qIndex] === question.correctIndex ? 'bg-emerald-50 text-emerald-800 dark:bg-emerald-950/30 dark:text-emerald-200' : 'bg-amber-50 text-amber-800 dark:bg-amber-950/30 dark:text-amber-200')}>
              <MarkdownText compact>{'**' + (answers[qIndex] === question.correctIndex ? 'Chính xác.' : 'Chưa đúng.') + '** ' + (question.explanation || 'Không có giải thích.')}
              </MarkdownText>
            </div>
          )}
        </Card>
      ))}

      <div className="flex flex-wrap items-center gap-2">
        {!submitted ? (
          <button type="button" className="btn-primary" disabled={answeredCount < questions.length} onClick={() => setSubmitted(true)}>Chấm điểm</button>
        ) : (
          <button type="button" className="btn-secondary" onClick={() => { setAnswers({}); setSubmitted(false); }}>Làm lại</button>
        )}
        {onRegenerate && (
          <button type="button" className="btn-ghost" disabled={regenerating} onClick={onRegenerate}>
            {regenerating && <Spinner className="h-4 w-4" />}
            Tạo bộ câu hỏi khác
          </button>
        )}
        {!submitted && answeredCount < questions.length && (<span className="text-xs text-slate-500 dark:text-slate-400">Còn {questions.length - answeredCount} câu chưa trả lời.</span>)}
      </div>
    </div>
  );
}
