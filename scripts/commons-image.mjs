#!/usr/bin/env node
// Tra & tải ảnh Wikimedia Commons có license cho phép (PD / CC0 / CC BY / CC BY-SA).
// Usage:
//   node scripts/commons-image.mjs search "sagittal plane" [--limit 8]
//   node scripts/commons-image.mjs get "File:Sliding Filament Theory.svg" [--out-base phys-1-2-sliding] [--width 1000] [--force]
//   node scripts/commons-image.mjs license "File:..." [--width 1000]
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const IMAGES_DIR = path.join(ROOT, 'client', 'public', 'curriculum', 'images');
const API = 'https://commons.wikimedia.org/w/api.php';
const UA = 'ExsmartCurriculumEditor/1.0 (educational textbook; contact: local-dev)';

const args = process.argv.slice(2);
const cmd = args[0];
function opt(name, fallback = '') {
  const i = args.indexOf('--' + name);
  if (i === -1) return fallback;
  return args[i + 1] && !args[i + 1].startsWith('--') ? args[i + 1] : 'true';
}
const has = (name) => args.includes('--' + name);

function stripHtml(s = '') {
  return String(s)
    .replace(/<style[\s\S]*?<\/style>/gi, ' ')
    .replace(/<[^>]+>/g, ' ')
    .replace(/&nbsp;/g, ' ')
    .replace(/&amp;/g, '&')
    .replace(/&quot;/g, '"')
    .replace(/&#0?39;|&apos;/g, "'")
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/\s+/g, ' ')
    .trim();
}

const ALLOWED =
  /^(public domain|pd\b|cc0|cc[- ]?zero|cc[- ]by([- ]sa)?(?:[- ]?\d(?:\.\d)?)?)/i;
function licenseAllowed(short, licenseCode = '') {
  const s = `${short || ''} ${licenseCode || ''}`.trim();
  if (/[- ](nc|nd)\b|\bnc\b|\bnd\b/i.test(s)) return false;
  if (/gfdl/i.test(s) && !/cc/i.test(s)) return false;
  return ALLOWED.test(short || '') || /^(pd|cc0|cc[- ]by|cc-by)/i.test(licenseCode || '');
}

async function api(params) {
  const url = new URL(API);
  for (const [k, v] of Object.entries({ format: 'json', origin: '*', ...params })) {
    url.searchParams.set(k, String(v));
  }
  const res = await fetch(url, { headers: { 'User-Agent': UA } });
  if (!res.ok) throw new Error(`Commons API ${res.status}`);
  return res.json();
}

function normalizePage(page) {
  const info = (page.imageinfo || [])[0] || {};
  const meta = info.extmetadata || {};
  const licenseShort = stripHtml(meta.LicenseShortName?.value || '');
  const licenseCode = stripHtml(meta.License?.value || '');
  const artist = stripHtml(meta.Artist?.value || '') || 'Không rõ tác giả';
  const credit = stripHtml(meta.Credit?.value || '');
  const desc = stripHtml(meta.ImageDescription?.value || '');
  return {
    title: page.title,
    pageUrl: info.descriptionurl || '',
    originalUrl: info.url || '',
    thumbUrl: info.thumburl || '',
    width: info.width || 0,
    height: info.height || 0,
    mime: info.mime || '',
    size: info.size || 0,
    licenseShort,
    licenseCode,
    artist,
    credit,
    desc,
    allowed: licenseAllowed(licenseShort, licenseCode),
  };
}

async function search(query) {
  const limit = Number(opt('limit', 8)) || 8;
  const data = await api({
    action: 'query',
    generator: 'search',
    gsrnamespace: 6,
    gsrsearch: `${query} filetype:bitmap|drawing`,
    gsrlimit: limit,
    prop: 'imageinfo',
    iiprop: 'url|size|mime|extmetadata',
    iiurlwidth: 800,
  });
  const pages = Object.values(data?.query?.pages || {}).sort(
    (a, b) => (a.index || 0) - (b.index || 0),
  );
  if (!pages.length) {
    console.log('Không tìm thấy kết quả cho: ' + query);
    console.log('Thử từ khoá tiếng Anh ngắn hơn (vd: "sarcomere", "knee joint", "glycolysis").');
    return;
  }
  for (const page of pages) {
    const p = normalizePage(page);
    console.log(
      `${p.allowed ? 'OK ' : 'NO '}${p.title}\n    ${p.width}×${p.height} ${p.mime || ''} · ${p.licenseShort || '?'} · ${p.artist}\n    ${p.pageUrl}`,
    );
    if (p.desc) console.log('    ' + p.desc.slice(0, 180));
  }
}

async function getInfo(title, width) {
  const data = await api({
    action: 'query',
    titles: title,
    prop: 'imageinfo',
    iiprop: 'url|size|mime|extmetadata',
    iiurlwidth: width,
  });
  const page = Object.values(data?.query?.pages || {})[0];
  if (!page || page.missing !== undefined || !page.imageinfo) {
    throw new Error('Không tìm thấy file trên Commons: ' + title);
  }
  return normalizePage(page);
}

function report(p) {
  console.log(`Title      : ${p.title}`);
  console.log(`License    : ${p.licenseShort || '?'}${p.licenseCode ? ` (${p.licenseCode})` : ''} ${p.allowed ? '[CHO PHÉP]' : '[KHÔNG CHO PHÉP]'}`);
  console.log(`Author     : ${p.artist}`);
  if (p.credit) console.log(`Credit     : ${p.credit.slice(0, 200)}`);
  console.log(`Size / MIME: ${p.width}×${p.height} · ${p.mime}`);
  console.log(`Page URL   : ${p.pageUrl}`);
  console.log(`Orig URL   : ${p.originalUrl}`);
  if (p.thumbUrl) console.log(`Thumb URL  : ${p.thumbUrl}`);
  if (p.desc) console.log(`Description: ${p.desc.slice(0, 300)}`);
}

async function download(url, dest) {
  const res = await fetch(url, { headers: { 'User-Agent': UA } });
  if (!res.ok) throw new Error(`Tải ảnh lỗi ${res.status}: ${url}`);
  const buf = Buffer.from(await res.arrayBuffer());
  fs.mkdirSync(path.dirname(dest), { recursive: true });
  fs.writeFileSync(dest, buf);
  return buf.length;
}

function extFromUrl(url, mime) {
  try {
    const p = new URL(url).pathname.toLowerCase();
    if (p.endsWith('.png')) return '.png';
    if (p.endsWith('.jpg') || p.endsWith('.jpeg')) return '.jpg';
    if (p.endsWith('.webp')) return '.webp';
    if (p.endsWith('.svg')) return '.svg';
  } catch {
    /* ignore */
  }
  if (mime === 'image/png') return '.png';
  if (mime === 'image/jpeg') return '.jpg';
  if (mime === 'image/svg+xml') return '.svg';
  if (mime === 'image/webp') return '.webp';
  return '';
}

async function get(title) {
  const width = Number(opt('width', 1000)) || 1000;
  const p = await getInfo(title, width);
  report(p);
  const outBase = opt('out-base', '');
  if (!outBase) return;
  if (!p.allowed && !has('force')) {
    console.error('TỪ CHỐI: license không nằm trong PD/CC0/CC BY/CC BY-SA. Dùng --force nếu thật sự có lý do.');
    process.exitCode = 1;
    return;
  }
  const isSvg = p.mime === 'image/svg+xml';
  const src = isSvg ? p.originalUrl : p.thumbUrl || p.originalUrl;
  let ext = isSvg ? '.svg' : extFromUrl(src, p.mime);
  if (!ext) {
    console.error('Không xác định được định dạng ảnh (có thể là GIF/TIFF không hỗ trợ).');
    process.exitCode = 1;
    return;
  }
  const dest = path.join(IMAGES_DIR, outBase + ext);
  if (fs.existsSync(dest) && !has('force')) {
    console.log(`Đã tồn tại: ${dest} (dùng --force để ghi đè)`);
  } else {
    const bytes = await download(src, dest);
    console.log(`Đã tải: ${dest} (${Math.round(bytes / 1024)} KB)`);
  }
  const author = p.artist.replace(/\|/g, '/').slice(0, 120);
  console.log('\nGợi ý dòng attribution (thêm vào tmp-book-rewrite/attribution-<module>.md):');
  console.log(`| \`${path.basename(dest)}\` | [${p.title.replace(/^File:/, '')}](${p.pageUrl}) | ${author} | ${p.licenseShort} |`);
}

if (cmd === 'search') {
  await search(args.slice(1).filter((a) => !a.startsWith('--') && a !== opt('limit')).join(' ')).catch((e) => {
    console.error('LỖI:', e.message);
    process.exitCode = 1;
  });
} else if (cmd === 'get' || cmd === 'license') {
  const title = args[1];
  if (!title) {
    console.error('Thiếu tên file, vd: "File:Sliding Filament Theory.svg"');
    process.exitCode = 1;
  } else {
    await get(title).catch((e) => {
      console.error('LỖI:', e.message);
      process.exitCode = 1;
    });
  }
} else {
  console.log('Usage:\n  node scripts/commons-image.mjs search "query" [--limit 8]\n  node scripts/commons-image.mjs get "File:XXX.svg" --out-base phys-1-2-xxx [--width 1000] [--force]');
}
