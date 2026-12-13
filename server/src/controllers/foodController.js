import { ApiError } from '../utils/ApiError.js';
import { FoodFavorite } from '../models/FoodFavorite.js';
import { getBarcodeProduct } from '../services/foods/barcodeLookup.js';
import { validateGtin } from '../services/foods/gtin.js';
import { foodFavoriteSchema } from '../validation/foods.js';

/** GET /foods/barcode/:code — tra cứu sản phẩm đóng gói theo mã vạch. */
export async function getBarcode(req, res) {
  const { ok, code, message } = validateGtin(req.params.code);
  if (!ok) throw ApiError.badRequest(message);
  const product = await getBarcodeProduct(code);
  res.json({ data: product });
}

/** GET /foods/favorites — danh sách món thường dùng, mới dùng gần đây lên đầu. */
export async function listFavorites(req, res) {
  const favorites = await FoodFavorite.find({ userId: req.userId })
    .sort({ lastUsedAt: -1, useCount: -1 })
    .limit(50)
    .lean();
  res.json({ data: { favorites } });
}

/**
 * POST /foods/favorites — lưu/cập nhật một món theo khẩu phần.
 * Trùng (tên + khẩu phần) thì cập nhật số liệu mới nhất thay vì tạo bản trùng.
 */
export async function createFavorite(req, res) {
  const data = foodFavoriteSchema.parse(req.body || {});
  const existing = await FoodFavorite.findOne({
    userId: req.userId,
    name: data.name,
    portion: data.portion,
  });
  if (existing) {
    existing.grams = data.grams;
    existing.calories = data.calories;
    existing.proteinG = data.proteinG;
    existing.carbsG = data.carbsG;
    existing.fatG = data.fatG;
    existing.source = data.source;
    existing.lastUsedAt = new Date();
    await existing.save();
    return res.json({ data: { favorite: existing } });
  }
  const favorite = await FoodFavorite.create({ userId: req.userId, ...data, lastUsedAt: new Date() });
  res.status(201).json({ data: { favorite } });
}

/** POST /foods/favorites/:id/use — ghi nhận một lần chọn dùng lại món này. */
export async function useFavorite(req, res) {
  const favorite = await FoodFavorite.findOneAndUpdate(
    { _id: req.params.id, userId: req.userId },
    { $inc: { useCount: 1 }, $set: { lastUsedAt: new Date() } },
    { returnDocument: 'after' },
  );
  if (!favorite) throw ApiError.notFound('Không tìm thấy món thường dùng');
  res.json({ data: { favorite } });
}

/** DELETE /foods/favorites/:id — xoá một món khỏi danh sách thường dùng. */
export async function deleteFavorite(req, res) {
  const favorite = await FoodFavorite.findOneAndDelete({ _id: req.params.id, userId: req.userId });
  if (!favorite) throw ApiError.notFound('Không tìm thấy món thường dùng');
  res.json({ data: { ok: true } });
}
