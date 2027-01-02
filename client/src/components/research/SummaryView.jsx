import { useEffect, useMemo, useRef, useState } from 'react';
import { summarySourcePdfUrl } from '../../api/summaries.js';
import { formatNumber } from '../../lib/format.js';
import FigureViewer from './FigureViewer.jsx';
import GlossaryText, {
  Definition,
  GlossaryActionsContext,
  GlossaryMatcherContext,
} from './GlossaryText.jsx';
import { mergeGlossary, createMatcher } from './summary/glossary.js';
import ArticleHeader, { Rating } from './summary/ArticleHeader.jsx';

const card =
  'min-w-0 rounded-[22px_18px_24px_20px] border-2 border-current p-4 shadow-[4px_4px_0_#1e1d1b] sm:p-6 dark:shadow-black';
const surface = 'bg-[#fffdf6] dark:bg-[#23201a]';
const mono = 'font-mono text-xs font-bold uppercase tracking-[0.06em]';
const grid = 'grid gap-4 md:grid-cols-2 md:[&>:last-child:nth-child(odd)]:col-span-2';
const tones = {
  yellow: 'bg-[#ffd84d]/20',
  blue: 'bg-[#7fc8f8]/20',
  purple: 'bg-[#b79cff]/20',
  red: 'bg-[#ff6b5a]/15',
  green: 'bg-[#9bd770]/20',
};
const solid = {
  yellow: 'bg-[#ffd84d]',
  blue: 'bg-[#7fc8f8]',
  purple: 'bg-[#b79cff]',
  green: 'bg-[#9bd770]',
  red: 'bg-[#ff6b5a]',
};
const labels = {
  data: ['Dữ kiện', 'blue'],
  author: ['Theo tác giả', 'yellow'],
  ai: ['Nhận xét của AI', 'purple'],
};
const meaningful = (text) =>
  typeof text === 'string' &&
  text.trim() &&
  !/^(không nêu trong bài|không áp dụng|đang xử lý|n\/a)[.…]*$/i.test(text.trim());
const lines = (items) => (Array.isArray(items) ? items.filter(meaningful) : []);

function Text({ text, type }) {
  const match = String(text || '').match(/^\s*\[(Dữ kiện|Tác giả diễn giải|Nhận xét của AI)\]\s*/i);
  const key = match
    ? { 'dữ kiện': 'data', 'tác giả diễn giải': 'author', 'nhận xét của ai': 'ai' }[
        match[1].toLowerCase()
      ]
    : type;
  const label = labels[key];
  return (
    <>
      {label && (
        <span
          className={`mr-2 inline-block rounded-md px-2 py-0.5 text-xs font-bold ${tones[label[1]]}`}
        >
          {label[0]}
        </span>
      )}
      <GlossaryText
        className="whitespace-pre-line"
        text={match ? text.slice(match[0].length) : text}
      />
    </>
  );
}

function List({ items, mode, type }) {
  if (!items.length) return null;
  const Tag = mode === 'numbers' ? 'ol' : 'ul';
  return (
    <Tag className={mode ? 'space-y-3' : 'list-disc space-y-2 pl-5'}>
      {items.map((item, i) => (
        <li key={i} className={mode ? 'flex items-start gap-2.5' : ''}>
          {mode && (
            <span
              aria-hidden="true"
              className={`mt-0.5 grid size-6 shrink-0 place-items-center rounded-full border-[1.5px] border-[#1e1d1b] font-mono text-xs font-bold text-[#1e1d1b] ${mode === 'numbers' ? solid.yellow : solid.green}`}
            >
              {mode === 'numbers' ? i + 1 : '✓'}
            </span>
          )}
          <span>
            <Text text={item} type={type} />
          </span>
        </li>
      ))}
    </Tag>
  );
}

function Navigation({ sections }) {
  const nav = useRef(null);
  const [active, setActive] = useState(sections[0].id);
  useEffect(() => {
    const anchors = sections.map((s) => document.getElementById(`summary-${s.id}`));
    const track = () => {
      const current = anchors.filter((el) => el && el.getBoundingClientRect().top <= 160).pop();
      setActive(current?.id.slice(8) || sections[0].id);
    };
    track();
    window.addEventListener('scroll', track, { passive: true });
    return () => window.removeEventListener('scroll', track);
  }, [sections]);
  useEffect(() => {
    const bar = nav.current;
    const link = bar.querySelector('[aria-current]');
    if (link) bar.scrollLeft = link.offsetLeft - (bar.clientWidth - link.offsetWidth) / 2;
  }, [active]);
  return (
    <nav
      ref={nav}
      aria-label="Mục lục bản tóm tắt"
      className={`sticky top-20 z-20 flex gap-1 overflow-x-auto rounded-full border-2 border-current p-1 shadow-[2px_2px_0_#1e1d1b] [scrollbar-width:none] ${surface}`}
    >
      {sections.map((s) => (
        <a
          key={s.id}
          href={`#summary-${s.id}`}
          aria-current={s.id === active ? 'location' : undefined}
          className="shrink-0 rounded-full px-3 py-2 text-xs font-bold hover:bg-[#ffd84d]/30 focus-visible:outline-offset-[-3px] aria-[current]:bg-[#ffd84d] aria-[current]:text-[#1e1d1b]"
        >
          {s.short}
        </a>
      ))}
    </nav>
  );
}

function Overview({ paragraph, quick, ready }) {
  const aside = quick.length > 0 || ready;
  // Preserve supplied paragraphs. Break long, single-block summaries only at sentence ends.
  const readingText = paragraph.includes('\n')
    ? paragraph
    : paragraph.replace(/(.{360,}?[.!?])\s+(?=\p{Lu}.{120})/gu, '$1\n\n');
  return (
    <div className={paragraph && aside ? 'grid items-start gap-5 md:grid-cols-[1.4fr_1fr]' : ''}>
      {paragraph && (
        <p className="max-w-[75ch] text-base leading-[1.75]">
          <Text text={readingText} />
        </p>
      )}
      {aside && (
        <div className="space-y-4 text-sm leading-relaxed">
          {!!quick.length && (
            <div className="space-y-3">
              <h4 className="text-base font-extrabold">Đọc trong 30 giây</h4>
              <List items={quick} mode="numbers" />
            </div>
          )}
          {ready && (
            <div className="rounded-2xl border-[1.5px] border-current bg-[#9bd770]/30 p-4">
              <h4 className="mb-2 font-extrabold">Dùng được cho PT chưa?</h4>
              <Text text={ready} type="ai" />
            </div>
          )}
        </div>
      )}
    </div>
  );
}

function Results({ overview, main, secondary }) {
  return (
    <>
      {overview && (
        <p className={`rounded-2xl p-4 ${tones.blue}`}>
          <Text text={overview} />
        </p>
      )}
      <details className="rounded-xl border border-current px-4 py-3 text-sm">
        <summary className="cursor-pointer font-bold">Cách đọc số liệu và nhãn</summary>
        <div className="mt-3 space-y-2">
          <p>
            <Text text="p-value dưới 0,05 thường được xem là có ý nghĩa thống kê. Hãy xem thêm độ lớn của hiệu quả để đánh giá ý nghĩa thực tế." />
          </p>
          <p>
            <Text text="KTC 95% càng rộng, ước lượng càng thiếu chính xác. Khi so sánh chênh lệch, xem khoảng có chứa 0 hay không." />
          </p>
          <p>
            Với Cohen’s d, 0,2 thường được coi là nhỏ, 0,5 là vừa và 0,8 là lớn. Mức hữu ích phụ
            thuộc vào mục tiêu tập luyện.
          </p>
          <p>Nhãn cho biết đâu là dữ kiện đo được, ý kiến của tác giả hoặc nhận xét của AI.</p>
        </div>
      </details>
      {main.map((r, i) => (
        <article key={i} className="space-y-3 border-t-2 border-dashed border-current/20 pt-5">
          <div className="flex items-start gap-3">
            <span className="grid size-7 shrink-0 place-items-center rounded-full border-2 border-[#1e1d1b] bg-[#7fc8f8] font-bold text-[#1e1d1b]">
              {i + 1}
            </span>
            <p className="text-base font-bold leading-relaxed">
              <Text text={r.finding} type={r.claimType} />
            </p>
          </div>
          {meaningful(r.plainMeaning) && (
            <div className={`space-y-1 rounded-2xl p-4 ${tones.green}`}>
              <h4 className={mono}>Nghĩa là gì trong phòng tập</h4>
              <p>
                <Text text={r.plainMeaning} />
              </p>
            </div>
          )}
          {meaningful(r.numbers) && (
            <div className="flex flex-wrap items-baseline gap-2">
              <span className={mono}>Số liệu gốc</span>
              <span className={`rounded-xl px-3 py-2 font-mono text-sm font-bold ${tones.yellow}`}>
                <Text text={r.numbers} />
              </span>
            </div>
          )}
          {meaningful(r.quote) && (
            <blockquote className="text-[13px] italic leading-relaxed">
              “<GlossaryText text={r.quote} />”{r.page > 0 && ` · trang ${r.page}`}
            </blockquote>
          )}
          {r.certainty && (
            <p className="text-[13px] leading-relaxed">
              <Rating rating={r.certainty.rating} prefix="Mức chắc chắn: " />{' '}
              <Text text={r.certainty.reason} />
            </p>
          )}
        </article>
      ))}
      {!!secondary.length && (
        <div className="space-y-3 border-t border-current/30 pt-4">
          <h4 className="text-lg font-extrabold">Kết quả phụ</h4>
          <ul className="list-disc space-y-2 pl-5">
            {secondary.map((r, i) => (
              <li key={i}>
                <Text text={r.finding} type={r.claimType} />
                {meaningful(r.numbers) && (
                  <>
                    {' '}
                    · <Text text={r.numbers} />
                  </>
                )}
              </li>
            ))}
          </ul>
        </div>
      )}
    </>
  );
}

function MechanismDiagram() {
  return (
    <figure>
      <figcaption className={mono}>Sơ đồ minh hoạ · Dây mắc nối tiếp</figcaption>
      <ol className="my-3 grid gap-2 sm:grid-cols-4">
        {[
          'Tay cầm / thanh: người tập kéo',
          'Dây đàn hồi: giãn trước',
          'Cáp máy: truyền lực',
          'Tạ: nhấc sau',
        ].map((step, i) => (
          <li key={step} className={`rounded-xl p-3 text-sm ${surface}`}>
            {i + 1}. {step}
          </li>
        ))}
      </ol>
      <p className="text-xs italic">Thứ tự truyền lực khi kéo. Hình minh hoạ không theo tỉ lệ.</p>
    </figure>
  );
}

function Study({ c, info, mechanism }) {
  const m = c.mechanism || {};
  const weight =
    meaningful(m.whyWeightStaysStill) &&
    !/^(không áp dụng|dữ kiện không|không có|không nêu)/i.test(m.whyWeightStaysStill);
  return (
    <>
      {meaningful(c.whyStudy) && (
        <p className={`rounded-2xl p-4 ${tones.purple}`}>
          <Text text={c.whyStudy} />
        </p>
      )}
      {!!info.length && (
        <dl className={grid}>
          {info.map(([label, value]) => (
            <div key={label}>
              <dt className={`${mono} mb-2`}>{label}</dt>
              <dd>
                <Text text={value} />
              </dd>
            </div>
          ))}
        </dl>
      )}
      {meaningful(c.measurementNote) && (
        <p className={`rounded-xl p-4 ${tones.yellow}`}>
          <Text text={c.measurementNote} />
        </p>
      )}
      {mechanism && (
        <div className={`space-y-3 rounded-2xl p-4 ${tones.blue}`}>
          <h4 className="text-base font-extrabold">Cơ chế can thiệp</h4>
          {meaningful(m.summary) && (
            <p>
              <Text text={m.summary} />
            </p>
          )}
          <List items={lines(m.steps)} mode="numbers" />
          {weight && (
            <p>
              <strong>Vì sao tạ đứng yên lúc đầu: </strong>
              <Text text={m.whyWeightStaysStill} />
            </p>
          )}
          {meaningful(m.analogy) && (
            <p className="italic">
              <Text text={m.analogy} />
            </p>
          )}
          {weight && /nối tiếp|in series/i.test(JSON.stringify(m)) && <MechanismDiagram />}
        </div>
      )}
    </>
  );
}

function Groups({ groups }) {
  return (
    <div className={grid}>
      {groups.map(([title, tone, items, note]) => (
        <div className={`rounded-2xl p-4 ${tones[tone]}`} key={title}>
          <h4 className="text-base font-extrabold">{title}</h4>
          {note && <p className="text-[13px]">{note}</p>}
          <div className="mt-3">
            <List items={items} />
          </div>
        </div>
      ))}
    </div>
  );
}

function Trust({ summary, abstractOnly }) {
  const c = summary.content || {};
  const v = c.verification || {};
  const warnings = lines(v.factsWarnings);
  return (
    <div className="space-y-3 text-sm leading-relaxed">
      <p>
        Nguồn: {abstractOnly ? 'bản cũ chỉ có abstract' : 'toàn văn bài báo'}. Hãy đối chiếu số liệu
        AI trích xuất với bài gốc.
      </p>
      {summary.reviewedAt ? (
        <p>
          Đã đối chiếu thủ công ngày {new Date(summary.reviewedAt).toLocaleDateString('vi-VN')}.
        </p>
      ) : v.passed === false || summary.needsReview ? (
        <p className={`rounded-xl p-3 ${tones.red}`}>
          Chưa qua kiểm tra tự động.{!!v.issues?.length && ` Còn ${v.issues.length} điểm chưa đạt.`}
        </p>
      ) : (
        v.passed === true && <p className="font-bold">Đã qua kiểm tra tự động.</p>
      )}
      {!!warnings.length && (
        <details className={`rounded-xl p-3 ${tones.yellow}`}>
          <summary className="cursor-pointer font-semibold">
            {warnings.length} trích dẫn chưa khớp hoàn toàn
          </summary>
          <List items={warnings} />
        </details>
      )}
      <List items={lines(c.confidence?.missingInfo)} />
    </div>
  );
}

export default function SummaryView({
  summary,
  paper,
  onSaveTerm,
  savedTerms,
  savingTerm,
  onMakeFlashcard,
  ...actions
}) {
  const c = summary.content || {};
  const abstractOnly =
    c.confidence?.basedOn === 'abstract_only' || summary.basedOn === 'abstract_only';
  const sourceLink = paper?.url || summary.sourceUrl || '';
  const pdfUrl =
    summary.sourceKind === 'user_pdf' && summary.pdfHash ? summarySourcePdfUrl(summary._id) : '';
  const [viewer, setViewer] = useState(null);
  const openFigure = (figure) => {
    if (pdfUrl && figure.page > 0) setViewer(figure);
    else window.open(sourceLink || pdfUrl, '_blank', 'noopener,noreferrer');
  };
  const glossary = useMemo(() => mergeGlossary(c.glossary), [c.glossary]);
  const match = useMemo(() => createMatcher(glossary), [glossary]);
  const paragraph = meaningful(c.tldr)
    ? c.tldr
    : meaningful(c.conclusion?.summary)
      ? c.conclusion.summary
      : '';
  const minutes = Math.max(1, Math.ceil(paragraph.split(/\s+/).length / 220));
  const quick = lines(c.quickRead?.lines);
  const ready = meaningful(c.quickRead?.readyForPt) && c.quickRead.readyForPt;
  const main = (c.mainResults || []).filter((item) => meaningful(item?.finding));
  const secondary = (c.secondaryResults || []).filter((item) => meaningful(item?.finding));
  const overview = meaningful(c.resultsOverview) && c.resultsOverview;
  const participants = [
    c.participants?.n ? `n = ${formatNumber(c.participants.n, 0)}` : '',
    c.participants?.description,
  ]
    .filter(Boolean)
    .join(' · ');
  const info = [
    ['Thiết kế', c.design],
    ['Người tham gia', participants],
    ['Can thiệp', c.intervention],
    ['Chỉ số đo', c.outcomes],
  ].filter(([, value]) => meaningful(value));
  const mechanism = Boolean(meaningful(c.mechanism?.summary) || lines(c.mechanism?.steps).length);
  const conclusion =
    meaningful(c.conclusion?.summary) &&
    c.conclusion.summary.trim() !== paragraph.trim() &&
    c.conclusion.summary;
  const points = lines(c.conclusion?.points);
  const limits = [
    ['Tác giả nêu', 'yellow', lines(c.limitationsStructured?.authors)],
    ['AI nhận thấy', 'purple', lines(c.limitationsStructured?.ai)],
  ].filter(([, , items]) => items.length);
  const app = c.application || {};
  const groups = [
    ['Có cơ sở', 'green', lines(app.supported), 'Dữ kiện trực tiếp từ nghiên cứu'],
    ['Chỉ là giả thuyết', 'yellow', lines(app.hypothesis), 'Tác giả đề xuất, chưa đo trực tiếp'],
    ['Chưa nên áp dụng', 'red', lines(app.notYet), 'AI nhận thấy bằng chứng còn hạn chế'],
    ['Bài không trả lời', 'purple', lines(app.unanswered), 'Câu hỏi còn mở'],
  ].filter(([, , items]) => items.length);
  const takeaways = lines(c.practicalTakeaways);
  const exclude = [app.notApplicableTo, c.whoItDoesNotApplyTo].find(meaningful);
  const statement = [c.benefitSignals?.statement, c.conflictOfInterest].find(meaningful);
  const flags = (c.benefitSignals?.flags || []).filter((f) => meaningful(f?.text));
  const checks = (c.selfCheck || []).filter(
    (item) => meaningful(item?.question) && meaningful(item.answer),
  );
  const figureText = (value) =>
    meaningful(value) &&
    !/^(?:(?:figure|fig\.?|table|hình|bảng)\s*\d+[a-z]?[.:]?$|không có (?:caption|chú thích)\b)/i.test(
      value.trim(),
    );
  const figures = (c.figures || []).filter(
    (f) => f && [f.title, f.caption, f.explanation].some(figureText),
  );

  const sections = [
    (paragraph || quick.length || ready) && {
      id: 'quick',
      short: 'Tóm tắt',
      title: 'Tóm tắt nhanh',
      color: 'yellow',
      tint: 'bg-[#fff4c5] dark:bg-[#37301d]',
      hint: paragraph && `Khoảng ${minutes} phút đọc`,
      body: <Overview paragraph={paragraph} quick={quick} ready={ready} />,
    },
    (overview || main.length || secondary.length) && {
      id: 'results',
      short: 'Kết quả',
      title: 'Số liệu & kết quả',
      color: 'blue',
      body: <Results overview={overview} main={main} secondary={secondary} />,
    },
    (info.length || meaningful(c.whyStudy) || meaningful(c.measurementNote) || mechanism) && {
      id: 'study',
      short: 'Thiết kế',
      title: 'Bối cảnh & thiết kế',
      color: 'purple',
      body: <Study c={c} info={info} mechanism={mechanism} />,
    },
    (conclusion || points.length) && {
      id: 'conclusion',
      short: 'Kết luận',
      title: 'Kết luận dễ hiểu',
      color: 'green',
      tint: 'bg-[#edf8dc] dark:bg-[#253022]',
      body: (
        <>
          {conclusion && (
            <p className="text-base leading-relaxed">
              <Text text={conclusion} />
            </p>
          )}
          <List items={points} mode="checks" />
        </>
      ),
    },
    (limits.length || lines(c.limitations).length) && {
      id: 'limits',
      short: 'Hạn chế',
      title: 'Hạn chế',
      color: 'red',
      body: limits.length ? <Groups groups={limits} /> : <List items={lines(c.limitations)} />,
    },
    (groups.length || takeaways.length || exclude) && {
      id: 'application',
      short: 'Áp dụng',
      title: 'Áp dụng cho PT',
      color: 'green',
      body: (
        <>
          {groups.length ? <Groups groups={groups} /> : <List items={takeaways} type="ai" />}
          {exclude && (
            <p className={`rounded-xl p-4 ${tones.red}`}>
              <strong>Không áp dụng cho: </strong>
              <Text text={exclude} />
            </p>
          )}
        </>
      ),
    },
    (statement || flags.length) && {
      id: 'funding',
      short: 'Tài trợ',
      title: 'Lợi ích & tài trợ',
      color: 'yellow',
      body: (
        <>
          {statement && (
            <p>
              <Text text={statement} />
            </p>
          )}
          {!!flags.length && (
            <div className={`space-y-2 rounded-xl p-4 ${tones.yellow}`}>
              <h4 className={mono}>Dấu hiệu cần lưu ý</h4>
              <List
                items={flags.map(
                  (f) =>
                    f.text + (f.source ? ` (${f.source}${f.page ? `, tr. ${f.page}` : ''})` : ''),
                )}
              />
            </div>
          )}
        </>
      ),
    },
    checks.length && {
      id: 'quiz',
      short: 'Tự kiểm tra',
      title: 'Tự kiểm tra',
      color: 'purple',
      body: checks.map((item, i) => (
        <details key={i} className={`rounded-xl p-4 ${tones.purple}`}>
          <summary className="cursor-pointer font-bold">
            {i + 1}. <Text text={item.question} />
          </summary>
          <p className="mt-3">
            <Text text={item.answer} type="ai" />
          </p>
        </details>
      )),
    },
    figures.length && {
      id: 'figures',
      short: 'Hình & bảng',
      title: 'Hình & bảng',
      color: 'blue',
      hint: 'AI giải thích dựa trên chú thích và nội dung bài.',
      body: (
        <div className={grid}>
          {figures.map((f, i) => (
            <article className={`space-y-3 rounded-2xl p-4 ${tones.blue}`} key={i}>
              <p className={mono}>
                {f.label || (f.kind === 'table' ? 'Bảng' : 'Hình')}
                {f.page > 0 && ` · Trang ${f.page}`}
              </p>
              {figureText(f.title) && (
                <h4 className="font-bold">
                  <Text text={f.title} />
                </h4>
              )}
              {figureText(f.caption) && (
                <p className="text-sm italic">
                  <Text text={f.caption} />
                </p>
              )}
              {figureText(f.explanation) && (
                <p>
                  <Text text={f.explanation} />
                </p>
              )}
              {meaningful(f.whatToLookFor) && (
                <p>
                  <strong>Cần chú ý: </strong>
                  <Text text={f.whatToLookFor} />
                </p>
              )}
              {(sourceLink || pdfUrl) && (
                <button type="button" className="btn-secondary" onClick={() => openFigure(f)}>
                  {pdfUrl && f.page > 0 ? `Xem hình · trang ${f.page}` : 'Xem trong bài gốc'}
                </button>
              )}
            </article>
          ))}
        </div>
      ),
    },
    {
      id: 'terms',
      short: 'Thuật ngữ',
      title: 'Thuật ngữ trong bài',
      color: 'purple',
      hint: 'Gồm cả thuật ngữ tham khảo. Rê chuột hoặc chạm vào từ gạch chân để xem nghĩa.',
      body: (
        <div className="grid items-start gap-3 md:grid-cols-2">
          {glossary.map((term, i) => (
            <details
              key={i}
              className="rounded-xl border border-current/30 px-4 py-3 open:bg-[#b79cff]/10"
            >
              <summary className="cursor-pointer text-sm leading-relaxed">
                <strong>{term.en}</strong> · {term.vi}
              </summary>
              <div className="mt-3">
                <Definition term={term} />
              </div>
            </details>
          ))}
        </div>
      ),
    },
    {
      id: 'trust',
      short: 'Độ tin cậy',
      title: 'Độ tin cậy',
      color: 'blue',
      body: <Trust summary={summary} abstractOnly={abstractOnly} />,
    },
  ].filter(Boolean);

  return (
    <GlossaryActionsContext.Provider
      value={{ onSaveTerm, savedTerms, savingTerm, onMakeFlashcard }}
    >
      <GlossaryMatcherContext.Provider value={match}>
        <div className="min-w-0 space-y-5 text-[15px] leading-[1.7] text-[#1e1d1b] [overflow-wrap:anywhere] dark:text-[#f3ecdb]">
          <div className={`${card} ${surface}`}>
            <ArticleHeader
              summary={summary}
              paper={paper}
              sourceLink={sourceLink}
              abstractOnly={abstractOnly}
              {...actions}
            />
          </div>
          <Navigation sections={sections} />
          {sections.map((s, i) => (
            <section
              key={s.id}
              id={`summary-${s.id}`}
              className={`${card} ${s.tint || surface} scroll-mt-36 space-y-4`}
            >
              <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                <span
                  className={`grid size-9 place-items-center rounded-xl border-2 border-[#1e1d1b] font-mono text-sm font-bold text-[#1e1d1b] ${solid[s.color]}`}
                >
                  {String(i + 1).padStart(2, '0')}
                </span>
                <h3 className="text-xl font-extrabold tracking-tight sm:text-2xl">{s.title}</h3>
                {s.hint && <span className="text-xs leading-relaxed">{s.hint}</span>}
              </div>
              {s.body}
            </section>
          ))}
          {viewer && (
            <FigureViewer
              src={pdfUrl}
              page={viewer.page}
              label={viewer.label}
              title={viewer.title}
              onClose={() => setViewer(null)}
            />
          )}
        </div>
      </GlossaryMatcherContext.Provider>
    </GlossaryActionsContext.Provider>
  );
}
