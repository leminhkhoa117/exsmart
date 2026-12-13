// Baseline latency measurement (rewrite plan P4 / Strategy muc 7).
// Usage: start the server under test first, then: node scripts/baseline-measure.mjs
// Env: BASE_URL (default http://127.0.0.1:4100), BASELINE_EMAIL, BASELINE_PASSWORD
const BASE = (process.env.BASE_URL || 'http://127.0.0.1:4100').replace(/\/$/, '');
const EMAIL = process.env.BASELINE_EMAIL || 'baseline-' + Date.now() + '@example.com';
const PASSWORD = process.env.BASELINE_PASSWORD || 'StrongPass987';
const N = Number(process.env.BASELINE_N || 30);

async function timed(path, opts = {}, cookie = '') {
  const t0 = performance.now();
  const res = await fetch(BASE + path, {
    ...opts,
    headers: { 'x-requested-with': 'XMLHttpRequest', ...(opts.headers || {}), ...(cookie ? { cookie } : {}) },
  });
  const text = await res.text();
  return { ms: performance.now() - t0, bytes: Buffer.byteLength(text), status: res.status, headers: res.headers, text };
}

function stats(samples) {
  const sorted = [...samples].sort((a, b) => a - b);
  const pick = (q) => sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))];
  const avg = samples.reduce((a, b) => a + b, 0) / samples.length;
  return { p50: pick(0.5), p95: pick(0.95), avg };
}

const health = await timed('/api/health');
if (health.status !== 200) { console.error('Server not up at', BASE, health.status, health.text); process.exit(1); }

const reg = await timed('/api/auth/register', {
  method: 'POST',
  headers: { 'content-type': 'application/json' },
  body: JSON.stringify({ email: EMAIL, password: PASSWORD, name: 'Lan Anh', remember: true }),
});
const cookie = (reg.headers.getSetCookie ? reg.headers.getSetCookie() : [reg.headers.get('set-cookie') || ''])
  .map((c) => String(c).split(';')[0]).filter(Boolean).join('; ');
if (reg.status >= 400) { console.error('register failed', reg.status, reg.text); process.exit(1); }

await timed('/api/metrics/2026-12-01', { method: 'PUT', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ weightKg: 80, steps: 9000 }) }, cookie);

const endpoints = [
  ['GET /api/health', '/api/health', {}],
  ['GET /api/me', '/api/me', {}],
  ['GET /api/metrics?days=3650', '/api/metrics?days=3650', {}],
  ['POST /api/calc/bmr', '/api/calc/bmr', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ sex: 'male', weightKg: 80, heightCm: 180, age: 30 }) }],
  ['POST /api/calc/one-rep-max', '/api/calc/one-rep-max', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ weightKg: 100, reps: 5 }) }],
];

console.log('base=' + BASE + ' n=' + N + ' user=' + EMAIL);
for (const [name, path, opts] of endpoints) {
  for (let i = 0; i < 3; i++) await timed(path, opts, cookie); // warmup
  const times = []; const sizes = [];
  for (let i = 0; i < N; i++) { const r = await timed(path, opts, cookie); times.push(r.ms); sizes.push(r.bytes); }
  const s = stats(times);
  const sAvg = sizes.reduce((a, b) => a + b, 0) / sizes.length;
  console.log(name + ': p50=' + s.p50.toFixed(1) + 'ms p95=' + s.p95.toFixed(1) + 'ms avg=' + s.avg.toFixed(1) + 'ms payloadAvg=' + Math.round(sAvg) + 'B');
}
