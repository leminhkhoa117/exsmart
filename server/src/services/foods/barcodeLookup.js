import { env } from '../../config/env.js';
import { FoodCache } from '../../models/FoodCache.js';
import { ApiError } from '../../utils/ApiError.js';
import { normalizeOpenFoodFactsProduct } from './gtin.js';

const OFF_BASE = 'https://world.openfoodfacts.org/api/v3/product';
const UPSTREAM_TIMEOUT_MS = 10000;
// Sản phẩm đã có hiếm khi đổi số liệu theo ngày; mã không tìm thấy có thể
// được cộng đồng bổ sung sau nên chỉ cache âm 7 ngày.
const FOUND_TTL_MS = 30 * 24 * 60 * 60 * 1000;
const MISSING_TTL_MS = 7 * 24 * 60 * 60 * 1000;

function userAgent() {
  const configured = String(env.OPENFOODFACTS_USER_AGENT || '').trim();
  if (configured) return configured;
  const email = String(env.CONTACT_EMAIL || 'dev@example.com').trim();
  return `PTBrain/1.0 (${email})`;
}

async function fetchOpenFoodFacts(gtin) {
  // OFF có lúc chậm/503 theo đợt (giới hạn toàn cục) — thử lại đúng một lần
  // sau nhịp ngắn thay vì báo lỗi ngay. 404 là đáp án dứt khoát, không retry.
  for (let attempt = 0; attempt <= 1; attempt += 1) {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), UPSTREAM_TIMEOUT_MS);
    try {
      const res = await fetch(`${OFF_BASE}/${encodeURIComponent(gtin)}.json`, {
        headers: {
          'User-Agent': userAgent(),
          Accept: 'application/json',
        },
        signal: controller.signal,
      });
      if (res.status === 404) return null;
      if (res.status === 503 && attempt === 0) continue;
      if (!res.ok) {
        throw new ApiError(502, 'UPSTREAM_UNAVAILABLE', 'Chưa tra cứu được mã vạch lúc này. Thử lại sau ít phút.');
      }
      return await res.json();
    } catch (error) {
      if (attempt === 0 && !(error instanceof ApiError)) continue;
      if (error instanceof ApiError) throw error;
      throw new ApiError(502, 'UPSTREAM_UNAVAILABLE', 'Chưa tra cứu được mã vạch lúc này. Thử lại sau ít phút.');
    } finally {
      clearTimeout(timer);
    }
  }
  throw new ApiError(502, 'UPSTREAM_UNAVAILABLE', 'Chưa tra cứu được mã vạch lúc này. Thử lại sau ít phút.');
}

function isFresh(doc) {
  if (!doc) return false;
  const age = Date.now() - new Date(doc.updatedAt).getTime();
  return age < (doc.found ? FOUND_TTL_MS : MISSING_TTL_MS);
}

/**
 * Tra cứu sản phẩm theo GTIN: cache Mongo trước, miss thì hỏi Open Food Facts
 * và chuẩn hoá về shape dùng chung. Không tìm thấy trả { found:false } để
 * client chuyển sang luồng nhập tay/AI ảnh mà không coi đây là lỗi hệ thống.
 */
export async function getBarcodeProduct(gtin) {
  const cached = await FoodCache.findOne({ gtin }).lean();
  if (isFresh(cached)) {
    return cached.payload;
  }

  const raw = await fetchOpenFoodFacts(gtin);
  const normalized = raw?.product ? normalizeOpenFoodFactsProduct(raw.product, gtin) : null;
  const payload = normalized || { found: false, gtin };

  await FoodCache.updateOne(
    { gtin },
    {
      $set: {
        found: Boolean(normalized),
        source: normalized?.source || '',
        payload,
      },
    },
    { upsert: true },
  );
  return payload;
}
