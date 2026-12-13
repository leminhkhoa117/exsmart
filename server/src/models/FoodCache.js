import mongoose from 'mongoose';

/**
 * Cache kết quả tra cứu mã vạch theo GTIN.
 * Lý do tồn tại: Open Food Facts giới hạn 15 req/phút/IP cho đọc sản phẩm —
 * một IP server dùng chung sẽ chạm trần nếu không cache. Kể cả kết quả
 * "không tìm thấy" cũng được cache ngắn hạn (negative cache) để người dùng
 * quét lại cùng một bao bì lạ không tốn thêm lượt gọi upstream.
 */
const foodCacheSchema = new mongoose.Schema(
  {
    gtin: { type: String, required: true, unique: true, index: true },
    found: { type: Boolean, required: true, default: false },
    source: { type: String, default: '' },
    // Shape đã chuẩn hoá (xem services/foods/gtin.js). Với found=false chỉ lưu { found:false, gtin }.
    payload: { type: mongoose.Schema.Types.Mixed, default: {} },
  },
  { timestamps: true },
);

export const FoodCache = mongoose.model('FoodCache', foodCacheSchema);
