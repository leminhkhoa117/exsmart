const styles = `
  @page { margin: 14mm; }
  body { max-width: 960px; margin: auto; padding: 1rem; color: #172c26;
         font: 14px/1.45 Arial, sans-serif; overflow-wrap: anywhere; }
  button { padding: .65rem 1rem; background: #185643; color: white; border: 0;
           border-radius: 5px; cursor: pointer; font: inherit; }
  h1, h2, thead { break-after: avoid; }
  h1 { margin: 0 0 .6rem; font: bold 1.8em Georgia, serif; }
  h2 { margin: 0 0 .4rem; font-size: 1.2em; }
  p { margin: .3em 0; white-space: pre-wrap; }
  header { columns: 2 20em; column-gap: 1.5rem; }
  header p { break-inside: avoid; margin: 0 0 .35em; }
  section { margin: 1.3rem 0; break-inside: avoid; }
  table { border-collapse: collapse; width: 100%; margin-bottom: .8rem; font-size: .92em; }
  th, td { text-align: left; vertical-align: top; border-bottom: 1px solid #bdcbc6;
           padding: .45em; white-space: pre-wrap; }
  th { border-top: 1px solid #185643; }
  tr { break-inside: avoid; }
  @media screen and (max-width: 600px) {
    section { overflow-x: auto; } table { min-width: 560px; }
  }
  @media print { button { display: none; } body { padding: 0; font-size: 10pt; } }
`;

export function printPlan(report) {
  const preview = window.open('', '_blank');
  if (!preview) throw new Error('popup blocked');
  preview.opener = null;
  const doc = preview.document;
  doc.documentElement.lang = 'vi';
  doc.title = report.filename;
  // Plan names, notes and food descriptions are untrusted plain text.
  function add(parent, tag, text) {
    const node = doc.createElement(tag);
    node.textContent = text ?? '';
    parent.append(node);
    return node;
  }
  const viewport = add(doc.head, 'meta');
  viewport.name = 'viewport';
  viewport.content = 'width=device-width, initial-scale=1';
  add(doc.head, 'style', styles);
  add(doc.body, 'button', 'In / Lưu PDF').onclick = () => preview.print();
  add(doc.body, 'p', report.title);
  add(doc.body, 'h1', report.name);
  const summary = add(doc.body, 'header');
  for (const [name, value] of report.info) add(summary, 'p', `${name}: ${value}`);
  for (const { title, tables } of report.sections) {
    const section = add(doc.body, 'section');
    add(section, 'h2', title);
    if (!tables.some((table) => table.rows.length)) add(section, 'p', 'Không có bài tập');
    for (const { headers, rows } of tables) {
      if (!rows.length) continue;
      const table = add(section, 'table');
      const head = add(add(table, 'thead'), 'tr');
      for (const header of headers) add(head, 'th', header);
      const body = add(table, 'tbody');
      for (const row of rows) {
        const tr = add(body, 'tr');
        for (const cell of row) add(tr, 'td', cell);
      }
    }
  }
  for (const [name, value] of report.appendix) {
    add(doc.body, 'h2', name);
    add(doc.body, 'p', value);
  }
  preview.focus();
  preview.print();
}
