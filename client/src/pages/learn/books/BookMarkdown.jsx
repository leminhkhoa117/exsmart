import { renderToStaticMarkup } from 'react-dom/server';
import remarkGfm from 'remark-gfm';
import MarkdownText from '../../../components/MarkdownText.jsx';
import { createBookMatcher } from './bookGlossary.js';
import { remarkBookGlossary } from './remarkBookGlossary.js';

const cache = new Map();
const MAX_CACHE = 500;
const DEFAULT_PLUGINS = [remarkGfm];

function toHtml(text, compact, className, glossary) {
  // Cùng một đoạn markdown ở 2 bài khác nhau có glossary khác nhau → scope theo slug bài.
  const scope = glossary?.[0]?.key?.split(':')[0] || '';
  const key = (compact ? 'c|' : 'n|') + scope + '|' + className + '|' + text;
  let html = cache.get(key);
  if (html == null) {
    if (cache.size >= MAX_CACHE) cache.clear();
    const plugins = glossary?.length
      ? [remarkGfm, [remarkBookGlossary, { match: createBookMatcher(glossary) }]]
      : DEFAULT_PLUGINS;
    html = renderToStaticMarkup(
      <MarkdownText compact={compact} className={className} remarkPlugins={plugins}>
        {text}
      </MarkdownText>,
    );
    cache.set(key, html);
  }
  return html;
}

/**
 * Markdown trong sách: parse + render một lần ra HTML tĩnh rồi cache theo nội dung.
 * Khi lật trang, lá sách mới chỉ chèn HTML đã cache (không chạy lại react-markdown),
 * nhờ đó mở lá nhanh và không tạo long task làm giật animation.
 *
 * Khi truyền `glossary` (buildBookGlossary của bài), các thuật ngữ chuyên ngành
 * trong đoạn được bọc thành span.book-term[data-glossary-term]; BookGlossaryLayer
 * bắt sự kiện hover/focus để mở popover giải thích.
 */
export default function BookMarkdown({ children, className = '', compact = false, glossary = null }) {
  if (!children) return null;
  const html = toHtml(String(children), compact, className, glossary);
  return <div style={{ display: 'contents' }} dangerouslySetInnerHTML={{ __html: html }} />;
}
