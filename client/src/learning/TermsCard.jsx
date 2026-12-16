import { useEffect, useState } from 'react';
import { useQueryClient, useMutation } from '@tanstack/react-query';
import { Alert, Card, Icon, Spinner } from '../components/ui.jsx';
import { createFlashcard } from '../api/learning.js';
import { createTerm } from '../api/summaries.js';
import { getErrorMessage } from '../api/client.js';

/** Thuật ngữ của bài: tạo flashcard cả loạt hoặc lưu từng thuật ngữ vào từ điển cá nhân. */
export default function TermsCard({ terms }) {
  const queryClient = useQueryClient();
  const [notice, setNotice] = useState(null);
  const [error, setError] = useState(null);

  const clearNotice = () => {
    setNotice(null);
    setError(null);
  };

  useEffect(() => {
    if (!notice && !error) return undefined;
    const timer = window.setTimeout(clearNotice, 4000);
    return () => window.clearTimeout(timer);
  }, [notice, error]);

  const addFlashcards = useMutation({
    mutationFn: async () => {
      let created = 0;
      let skipped = 0;
      for (const term of terms) {
        try {
          await createFlashcard({
            front: `${term.en} — ${term.vi}`,
            back: term.def,
          });
          created += 1;
        } catch (err) {
          // Trùng thẻ hoặc lỗi khác: đếm là bỏ qua, không dừng cả loạt.
          if (err?.response?.status === 409) skipped += 1;
          else throw err;
        }
      }
      return { created, skipped };
    },
    onSuccess: ({ created, skipped }) => {
      queryClient.invalidateQueries({ queryKey: ['flashcards'] });
      setNotice(
        skipped
          ? `Đã thêm ${created} flashcard (${skipped} thẻ đã tồn tại).`
          : `Đã thêm ${created} flashcard từ thuật ngữ của bài.`,
      );
      setError(null);
    },
    onError: (err) => {
      setError(getErrorMessage(err));
      setNotice(null);
    },
  });

  const addTerm = useMutation({
    mutationFn: (term) =>
      createTerm({ en: term.en, vi: term.vi, explanation: term.def }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['terms'] });
      setNotice('Đã lưu vào từ điển cá nhân.');
      setError(null);
    },
    onError: (err) => {
      setError(getErrorMessage(err));
      setNotice(null);
    },
  });

  return (
    <Card className="overflow-hidden !p-0">
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line px-4 py-3.5 dark:border-white/[0.08]">
        <h3 className="font-display text-[16px] font-semibold text-slate-900 dark:text-white">
          Thuật ngữ của bài
        </h3>
        <button
          type="button"
          className="btn-secondary !py-1 !text-xs"
          disabled={addFlashcards.isPending}
          onClick={() => addFlashcards.mutate()}
        >
          {addFlashcards.isPending ? (
            <Spinner className="h-3.5 w-3.5" />
          ) : (
            <Icon name="cards" className="h-3.5 w-3.5" />
          )}
          Tạo flashcard ({terms.length})
        </button>
      </div>

      {(notice || error) && (
        <div className="px-4 pt-3">
          {notice && <Alert tone="success">{notice}</Alert>}
          {error && <Alert tone="danger">{error}</Alert>}
        </div>
      )}

      <div className="grid gap-px bg-line sm:grid-cols-2 dark:bg-white/[0.08]">
        {terms.map((term) => (
          <div
            key={term.en}
            className="group flex flex-col gap-1.5 bg-surface p-4"
          >
            <div className="flex items-start justify-between gap-2">
              <div className="min-w-0">
                <p className="font-mono text-[11px] uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
                  {term.en}
                </p>
                <p className="mt-0.5 font-display text-[14.5px] font-semibold leading-snug text-slate-800 dark:text-slate-100">
                  {term.vi}
                </p>
              </div>
              <button
                type="button"
                className="btn-ghost shrink-0 !px-2 !py-1 !text-[11px] opacity-0 transition-opacity focus-visible:opacity-100 group-hover:opacity-100"
                disabled={addTerm.isPending}
                onClick={() => addTerm.mutate(term)}
              >
                + Từ điển
              </button>
            </div>
            <p className="text-[12.5px] leading-relaxed text-slate-500 dark:text-slate-400">
              {term.def}
            </p>
          </div>
        ))}
      </div>
    </Card>
  );
}
