import { Icon } from '../../ui.jsx';
import { summaryExportUrl, summaryPdfUrl } from '../../../api/summaries.js';
import { formatDoi } from '../../../lib/format.js';
import GlossaryText from '../GlossaryText.jsx';

const axes = [
  ['design', 'Thiết kế', 'bg-[#7fc8f8]/20'],
  ['certainty', 'Độ chắc chắn', 'bg-[#b79cff]/20'],
  ['relevance', 'Liên quan tới PT', 'bg-[#9bd770]/20'],
];
const ratingColors = { cao: 'bg-[#9bd770]', vừa: 'bg-[#ffd84d]', thấp: 'bg-[#ff8678]' };
const pill =
  'inline-block rounded-full border-[1.5px] border-[#1e1d1b] px-2.5 py-1 text-xs font-bold text-[#1e1d1b]';

export function Rating({ rating, prefix = '' }) {
  return rating ? (
    <span className={`${pill} ${ratingColors[rating] || 'bg-[#fbf7ec]'}`}>
      {prefix}
      {rating}
    </span>
  ) : null;
}

export default function ArticleHeader({
  summary,
  paper,
  sourceLink,
  abstractOnly,
  onToggleFavorite,
  favorite,
  onApply,
  onAsk,
  onDelete,
  deleting,
  onRefresh,
  refreshing,
  onReview,
  reviewing,
}) {
  const c = summary.content || {};
  const meta = c.metadata || {};
  const authors = meta.authors?.length ? meta.authors : paper?.authors || [];
  const doi = meta.doi || paper?.doi || '';
  const volume = meta.volume || paper?.volume;
  const issue = meta.issue || paper?.issue;
  const citation = [
    meta.journal || paper?.journal,
    meta.year || paper?.year,
    volume && `${volume}${issue ? `(${issue})` : ''}`,
    meta.pages || paper?.pages,
  ].filter(Boolean);
  const available = axes.filter(
    ([key]) => c.evidenceAxes?.[key]?.reason || c.evidenceAxes?.[key]?.rating,
  );
  const locked = abstractOnly || summary.needsReview;
  const action = 'btn-ghost !px-2 !py-1.5 !text-xs';
  const flag = 'rounded-full border-[1.5px] border-current px-2.5 py-1 text-xs font-semibold';
  return (
    <header className="space-y-4">
      <div className="flex flex-wrap items-center gap-2">
        {c.studyType && (
          <span className={`${pill} bg-[#7fc8f8] !rounded-2xl`}>
            <GlossaryText text={c.studyType} />
          </span>
        )}
        {paper?.isRetracted && <span className={`${pill} bg-[#ff8678]`}>Bài đã bị rút</span>}
        {/cấp tính|acute/i.test(c.studyType) && (
          <span className={flag}>Cấp tính · 1 set/1 buổi</span>
        )}
        {summary.cached && <span className={flag}>Lấy từ cache</span>}
        {summary.isLegacy && <span className={`${pill} bg-[#ffd84d]`}>Bản cũ · Nên tạo lại</span>}
        {summary.needsReview && <span className={`${pill} bg-[#ff8678]`}>Cần đối chiếu</span>}
        {available.length === 3 && <span className={flag}>3 trục bằng chứng</span>}
        {!available.length && !!c.evidenceLevel?.level && (
          <span className={flag}>Mức bằng chứng {c.evidenceLevel.level}/5</span>
        )}
      </div>
      <div>
        <h2 className="text-balance text-2xl font-extrabold leading-[1.22] tracking-[-0.025em] sm:text-[30px] sm:leading-[1.2]">
          <GlossaryText text={meta.title || paper?.title || 'Bản tóm tắt bài nghiên cứu'} />
        </h2>
        {!!authors.length && <p className="mt-3 text-sm font-semibold">{authors.join(', ')}</p>}
        <div className="mt-1 flex flex-wrap gap-x-3 font-mono text-xs leading-relaxed">
          {citation.join(' · ')}
          {doi && (
            <a
              href={`https://doi.org/${doi.replace(/^https?:\/\/(dx\.)?doi\.org\//i, '')}`}
              target="_blank"
              rel="noreferrer"
              className="underline underline-offset-2"
            >
              DOI {formatDoi(doi)}
            </a>
          )}
        </div>
      </div>
      <div className="flex flex-wrap items-center gap-x-1 gap-y-2">
        <button
          type="button"
          className="btn-ghost !px-2 !text-xl"
          onClick={onToggleFavorite}
          title={favorite ? 'Bỏ ghim khỏi thư viện' : 'Ghim vào thư viện'}
          aria-pressed={favorite}
          aria-label="Ghim vào thư viện"
        >
          {favorite ? '★' : '☆'}
        </button>
        {onAsk && (
          <button type="button" className="btn-secondary !px-3 !text-xs" onClick={onAsk}>
            <Icon name="book" className="size-4" />
            Hỏi đáp
          </button>
        )}
        {onApply && (
          <button
            type="button"
            onClick={onApply}
            disabled={locked}
            className="btn-primary !px-3 !text-xs disabled:opacity-60"
            title={
              locked ? 'Chưa thể áp dụng bản này vào giáo án' : 'Đề xuất chỉnh giáo án từ bài này'
            }
          >
            <Icon name="target" className="size-4" />
            Áp dụng vào plan
          </button>
        )}
        <a
          href={summaryExportUrl(summary._id)}
          className={action}
          aria-label="Tải bản tóm tắt dạng Markdown"
        >
          <Icon name="download" className="size-4" />
          .md
        </a>
        <a
          href={summaryPdfUrl(summary._id)}
          className={action}
          aria-label="Tải bản tóm tắt dạng PDF"
        >
          .pdf
        </a>
        {onRefresh && !abstractOnly && (
          <button type="button" disabled={refreshing} onClick={onRefresh} className={action}>
            <Icon name="refresh" className="size-4" />
            Tạo lại
          </button>
        )}
        {sourceLink && (
          <a
            href={sourceLink}
            target="_blank"
            rel="noreferrer"
            className={action}
            title="Mở bài gốc"
            aria-label="Mở bài gốc"
          >
            <Icon name="external" className="size-4" />
          </a>
        )}
        <button
          type="button"
          className={`${action} !text-[#a02c1c] dark:!text-[#ff998c]`}
          onClick={onDelete}
          disabled={deleting}
          title="Xóa bản tóm tắt"
          aria-label="Xóa bản tóm tắt"
        >
          <Icon name="trash" className="size-4" />
        </button>
      </div>
      {!!available.length && (
        <div className="grid gap-3 md:grid-flow-col md:auto-cols-fr">
          {available.map(([key, label, color]) => {
            const axis = c.evidenceAxes[key];
            return (
              <div key={key} className={`rounded-2xl p-3.5 ${color}`}>
                <div className="mb-1.5 flex flex-wrap items-center justify-between gap-1">
                  <strong className="font-mono text-xs uppercase tracking-wide">{label}</strong>
                  <Rating rating={axis.rating} />
                </div>
                <p className="text-[13px] leading-relaxed">
                  <GlossaryText text={axis.reason} />
                </p>
              </div>
            );
          })}
        </div>
      )}
      {abstractOnly && (
        <p className="rounded-2xl border-2 border-current bg-[#ffd84d]/25 p-4 text-sm">
          <strong>Bản cũ chỉ dựa trên abstract.</strong> Hãy dùng toàn văn hoặc tải PDF để tạo bản
          mới trước khi áp dụng vào giáo án.
        </p>
      )}
      {summary.needsReview && (
        <div className="rounded-2xl border-2 border-current bg-[#ff6b5a]/15 p-4 text-sm leading-relaxed">
          <strong>Chưa qua kiểm tra tự động.</strong> Bạn vẫn có thể đọc và xuất bản tóm tắt. Hãy
          đối chiếu số liệu với PDF gốc hoặc tạo lại trước khi áp dụng vào giáo án.
          {onReview && (
            <div className="mt-2">
              <button
                type="button"
                className="btn-secondary !h-auto min-h-9 !whitespace-normal !py-2 !text-xs"
                onClick={onReview}
                disabled={reviewing}
              >
                {reviewing ? 'Đang ghi nhận...' : 'Tôi đã đối chiếu PDF gốc — cho phép áp dụng'}
              </button>
            </div>
          )}
        </div>
      )}
    </header>
  );
}
