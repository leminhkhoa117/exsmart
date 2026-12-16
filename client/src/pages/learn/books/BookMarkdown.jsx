import { renderToStaticMarkup } from 'react-dom/server';
import MarkdownText from '../../../components/MarkdownText.jsx';

const cache = new Map();
const MAX_CACHE = 500;

function toHtml(text, compact, className) {
  const key = (compact ? 'c|' : 'n|') + className + '|' + text;
  let html = cache.get(key);
  if (html == null) {
    if (cache.size >= MAX_CACHE) cache.clear();
    html = renderToStaticMarkup(
      <MarkdownText compact={compact} className={className}>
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
 */
export default function BookMarkdown({ children, className = '', compact = false }) {
  if (!children) return null;
  const html = toHtml(String(children), compact, className);
  return <div style={{ display: 'contents' }} dangerouslySetInnerHTML={{ __html: html }} />;
}
