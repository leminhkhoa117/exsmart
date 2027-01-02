// Remark plugin: bọc lần xuất hiện ĐẦU TIÊN của mỗi thuật ngữ trong văn bản markdown
// thành <span class="book-term" data-glossary-term="<slug>:<index>" role="button" tabindex="0">.
// Chạy trên AST (trước khi ReactMarkdown dựng HTML) nên không phá cú pháp markdown,
// không khớp nhầm trong code / link / ảnh. Popover do BookGlossaryLayer đảm nhiệm
// bằng event delegation trên document, vì HTML được cache tĩnh qua BookMarkdown.

const SKIP_TYPES = new Set([
  'link',
  'linkReference',
  'definition',
  'code',
  'inlineCode',
  'image',
  'imageReference',
  'html',
]);

function glossarySpan(part) {
  return {
    type: 'bookGlossaryTerm',
    children: [{ type: 'text', value: part.label }],
    data: {
      hName: 'span',
      hProperties: {
        className: 'book-term',
        dataGlossaryTerm: part.term.key,
        role: 'button',
        tabIndex: 0,
      },
    },
  };
}

export function remarkBookGlossary(options = {}) {
  const match = options.match;
  return (tree) => {
    if (typeof match !== 'function') return;
    const walk = (node) => {
      if (!node || typeof node !== 'object' || SKIP_TYPES.has(node.type) || !Array.isArray(node.children)) {
        return;
      }
      let changed = false;
      const next = [];
      for (const child of node.children) {
        if (child?.type === 'text' && typeof child.value === 'string') {
          const parts = match(child.value);
          if (parts.some((part) => typeof part === 'object' && part?.term?.key)) {
            changed = true;
            for (const part of parts) {
              if (typeof part === 'string') {
                if (part) next.push({ type: 'text', value: part });
              } else if (part?.term?.key) {
                next.push(glossarySpan(part));
              } else if (part?.label) {
                next.push({ type: 'text', value: part.label });
              }
            }
          } else {
            next.push(child);
          }
        } else {
          walk(child);
          next.push(child);
        }
      }
      if (changed) node.children = next;
    };
    walk(tree);
  };
}
