import { createMatcher } from '../../../components/research/summary/glossary.js';

/** Thêm một biến thể khoá tra cứu (không trùng, không phân biệt hoa thường). */
function addVariant(out, seen, raw) {
  const value = String(raw || '')
    .replace(/\s+/g, ' ')
    .trim();
  if (!value) return;
  const lower = value.toLowerCase();
  if (seen.has(lower)) return;
  seen.add(lower);
  out.push(value);
}

/** Thêm một biến thể tự suy ra; bỏ mảnh quá ngắn/đơn lẻ để tránh bôi đen nhầm từ phổ thông. */
function addAutoVariant(out, seen, raw) {
  const value = String(raw || '')
    .replace(/\s+/g, ' ')
    .trim();
  if (!value) return;
  if (value.length < 5 && !value.includes(' ')) return;
  const lower = value.toLowerCase();
  if (seen.has(lower)) return;
  seen.add(lower);
  out.push(value);
}

/**
 * Mọi cách viết có thể khớp của một thuật ngữ sách: en, vi, aliases,
 * cộng biến thể tự tách theo dấu "/" ";" và phần trong ngoặc ( ) (chỉ phần
 * dài >= 5 ký tự hoặc có khoảng trắng, để "Gấp / duỗi" không tự bôi đen "gấp").
 */
export function bookTermKeys(term) {
  const out = [];
  const seen = new Set();
  const push = (raw) => addVariant(out, seen, raw);
  const auto = (raw) => addAutoVariant(out, seen, raw);
  const sources = [term?.en, term?.vi, ...(Array.isArray(term?.aliases) ? term.aliases : [])];
  for (const raw of sources) {
    const value = String(raw || '').trim();
    if (!value) continue;
    push(value);
    for (const part of value.split(/\s*[/;]\s*/)) auto(part);
    const open = value.indexOf('(');
    const close = value.indexOf(')', open + 1);
    if (open > 0) auto(value.slice(0, open));
    if (open >= 0 && close > open + 1) auto(value.slice(open + 1, close));
  }
  return out;
}

/** Khoá duy nhất của một thuật ngữ trong sách: "<slug-bài>:<vị trí>". */
export function bookTermKey(slug, index) {
  return `${slug}:${index}`;
}

/**
 * Chuyển terms[] của bài học sang dạng glossary dùng chung với phần tóm tắt nghiên cứu:
 * { key, en, vi, explanation, example, aliases }.
 * `key` gắn vào span trong HTML tĩnh (data-glossary-term) để lớp popover tra cứu.
 */
export function buildBookGlossary(slug, terms) {
  if (!slug || !Array.isArray(terms)) return [];
  const list = [];
  terms.forEach((term) => {
    if (!term?.en) return;
    const en = String(term.en).trim();
    const vi = String(term.vi || '').trim();
    const base = new Set([en.toLowerCase(), vi.toLowerCase()]);
    const aliases = bookTermKeys(term).filter((key) => !base.has(key.toLowerCase()));
    list.push({
      key: bookTermKey(slug, list.length),
      en,
      vi,
      explanation: String(term.def || '').trim(),
      example: String(term.example || '').trim(),
      aliases,
      lessonSlug: slug,
    });
  });
  return list;
}

/**
 * Matcher dùng chung logic với GlossaryText (cùng quy tắc biên từ, độ dài khoá >= 3),
 * nhưng mỗi thuật ngữ chỉ được bọc ở lần xuất hiện đầu tiên trong cả khối markdown
 * (remark gọi matcher lần lượt theo từng text node) để bài đọc bớt rối mắt.
 */
export function createBookMatcher(glossary) {
  const match = createMatcher(glossary || []);
  const used = new Set();
  return (text) =>
    match(text).map((part) => {
      if (typeof part === 'string') return part;
      if (used.has(part.term.key)) return part.label;
      used.add(part.term.key);
      return part;
    });
}
