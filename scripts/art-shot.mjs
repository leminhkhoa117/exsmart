/**
 * Chụp close-up một vùng/node trong app hoặc art-preview để kiểm chứng bằng mắt.
 * Cách dùng:
 *   node scripts/art-shot.mjs --id <art-id> --out <file.png> [--scale 2]
 *   node scripts/art-shot.mjs --url "/src/art-preview.html?view=icons&group=nav" --selector "#icons-nav" --out <file.png>
 *   node scripts/art-shot.mjs --url "/" --selector "h1" --out <file.png> --motion
 */
import { chromium } from 'playwright';
import fs from 'node:fs';
import path from 'node:path';

const args = {};
for (let i = 2; i < process.argv.length; i += 1) {
  const token = process.argv[i];
  if (token.startsWith('--')) {
    const key = token.slice(2);
    const next = process.argv[i + 1];
    if (!next || next.startsWith('--')) args[key] = true;
    else {
      args[key] = next;
      i += 1;
    }
  }
}

const base = args.base || 'http://127.0.0.1:5173';
let target = args.url;
if (!target) {
  if (!args.id) {
    console.error('Thiếu --id hoặc --url');
    process.exit(1);
  }
  target = '/src/art-preview.html?id=' + encodeURIComponent(args.id);
}
const selector = args.selector || '#art-stage';
const out = args.out || path.join('C:/Users/ADMIN/AppData/Local/Temp/opencode/verify', (args.id || 'shot') + '.png');
fs.mkdirSync(path.dirname(out), { recursive: true });

const browser = await chromium.launch({ executablePath: 'C:/Program Files/Google/Chrome/Application/chrome.exe' });
const context = await browser.newContext({
  viewport: { width: Number(args.width || 1600), height: Number(args.height || 1400) },
  deviceScaleFactor: Number(args.scale || 2),
  reducedMotion: args.motion ? 'no-preference' : 'reduce',
  colorScheme: args.dark ? 'dark' : 'light',
});
const page = await context.newPage();
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(m.text());
});
await page.goto(base + target, { waitUntil: 'networkidle', timeout: 45000 });
await page.evaluate(() => document.fonts.ready);
if (args.scroll) {
  await page.locator(args.scroll).first().scrollIntoViewIfNeeded();
}
if (args.hover) await page.locator(args.hover).first().hover();
if (args.full) {
  await page.screenshot({ path: out, fullPage: true });
} else {
  const loc = page.locator(selector).first();
  await loc.waitFor({ state: 'visible', timeout: 15000 });
  await page.waitForTimeout(Number(args.wait || 350));
  await loc.screenshot({ path: out });
}
console.log('shot:', out, errors.length ? 'ERRORS=' + JSON.stringify(errors) : 'no-console-errors');
await browser.close();
