import { expect, request as playwrightRequest, test } from '@playwright/test';

const API = process.env.E2E_API_URL || 'http://127.0.0.1:4100';
const password = 'Q7m!zR2pL9#x';
const email = 'journey-' + Date.now() + '-' + Math.random().toString(36).slice(2, 8) + '@example.com';
const headers = { 'X-Requested-With': 'XMLHttpRequest' };

test.describe.configure({ mode: 'serial' });

function todayKeyVN() {
  const shifted = new Date(Date.now() + 7 * 60 * 60 * 1000);
  return shifted.toISOString().slice(0, 10);
}

async function apiAuthed() {
  const api = await playwrightRequest.newContext({ baseURL: API });
  const registered = await api.post('/api/auth/register', {
    data: { name: 'Journey Test', email, password, remember: true },
    headers,
  });
  expect(registered.ok()).toBeTruthy();
  const welcomeSeen = await api.post('/api/me/welcome-seen', { headers });
  expect(welcomeSeen.ok()).toBeTruthy();
  return api;
}

async function loginViaUi(page) {
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  await page.goto('/login');
  await page.locator('input[name="email"]').fill(email);
  await page.locator('input[name="password"]').fill(password);
  await page.getByRole('button', { name: 'Đăng nhập' }).click();
  await expect(page).toHaveURL(/\/dashboard$/);
  return errors;
}

test('seed du lieu qua API cho cac journey UI', async () => {
  const api = await playwrightRequest.newContext({ baseURL: API });
  const login = await api.post('/api/auth/login', { data: { email, password, remember: true }, headers });
  // User chua ton tai trong lan chay nay neu test nay chay truoc: dang ky moi.
  if (!login.ok()) {
    const registered = await api.post('/api/auth/register', {
      data: { name: 'Journey Test', email, password, remember: true },
      headers,
    });
    expect(registered.ok()).toBeTruthy();
    await api.post('/api/me/welcome-seen', { headers });
  }
  const today = todayKeyVN();
  const metric = await api.put('/api/metrics/' + today, { data: { weightKg: 70 }, headers });
  expect(metric.ok()).toBeTruthy();
  const meal = await api.post('/api/meals/manual', {
    data: {
      dateKey: today,
      mealType: 'lunch',
      items: [{ name: 'Cơm gà journey', portion: '1 bát', calories: 650, proteinG: 35, carbsG: 70, fatG: 20 }],
    },
    headers,
  });
  expect(meal.ok()).toBeTruthy();
  const program = await api.post('/api/programs', {
    data: {
      name: 'Giáo án journey',
      daysPerWeek: 1,
      days: [{ name: 'Ngày 1', exercises: [{ name: 'Squat', muscleGroup: 'quads', sets: 3, repRange: { min: 8, max: 12 }, targetRir: 2, restSec: 120 }] }],
    },
    headers,
  });
  expect(program.ok()).toBeTruthy();
  const longText = ('Nghiên cứu này cho thấy việc tăng tải dần giúp tăng 12% sức mạnh cơ bắp sau tám tuần tập luyện đều đặn ở những người tập lâu năm. ').repeat(45)
    + ' In conclusion, tăng tải dần là chiến lược hiệu quả. Limitations: mẫu còn nhỏ.';
  const summary = await api.post('/api/summaries', { data: { text: longText }, headers, timeout: 120000 });
  expect(summary.status()).toBe(202);
  const summaryBody = await summary.json();
  const summaryId = summaryBody.data.summary._id;
  // Cho job tom tat (fake AI) hoan tat
  for (let i = 0; i < 60; i++) {
    const got = await api.get('/api/summaries/' + summaryId, { headers });
    const body = await got.json();
    if (body.data?.summary?.status === 'ready') break;
    if (body.data?.summary?.status === 'failed') throw new Error('summary failed: ' + JSON.stringify(body));
    await new Promise((r) => setTimeout(r, 500));
  }
  await api.dispose();
});

test('cac trang chinh render khong loi', async ({ page }) => {
  const errors = await loginViaUi(page);
  await expect(page.getByRole('heading', { name: 'Hôm nay' })).toBeVisible();

  await page.goto('/body-log');
  await expect(page.getByRole('heading', { name: 'Theo dõi cơ thể' })).toBeVisible();
  await expect(page.getByText(/70/)).toBeVisible({ timeout: 10000 });

  await page.goto('/calculators');
  await expect(page.getByRole('heading', { name: 'Máy tính chỉ số' })).toBeVisible();

  await page.goto('/training');
  await expect(page.locator('h1, h2').first()).toBeVisible();

  await page.goto('/learn');
  await expect(page.locator('h1, h2').first()).toBeVisible();

  await page.goto('/muscles');
  await expect(page.getByRole('heading', { name: 'Cơ bắp 3D' })).toBeVisible();

  await page.goto('/body-assessment');
  await expect(page.getByRole('heading', { name: 'AI đánh giá thể trạng' })).toBeVisible();

  await page.goto('/settings');
  await expect(page.getByRole('heading', { name: 'Cài đặt' })).toBeVisible();

  expect(errors).toEqual([]);
});

test('nutrition hien thi bua da seed', async ({ page }) => {
  const errors = await loginViaUi(page);
  await page.goto('/nutrition');
  await expect(page.getByRole('heading', { name: 'Dinh dưỡng' })).toBeVisible();
  await expect(page.getByText(/Cơm gà journey/)).toBeVisible({ timeout: 10000 });
  expect(errors).toEqual([]);
});

test('research tai duoc va khong loi trang', async ({ page }) => {
  const errors = await loginViaUi(page);
  await page.goto('/research');
  await expect(page.locator('h1, h2').first()).toBeVisible();
  expect(errors).toEqual([]);
});
