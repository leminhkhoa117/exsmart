import mongoose from 'mongoose';

/**
 * Món ăn thường dùng của từng người dùng: lưu một món kèm khẩu phần và số liệu
 * tại khẩu phần đó để các ngày sau chọn lại trong một chạm, không phải nhập lại.
 * Khớp duy nhất theo (userId, name, portion) — lưu lại cùng một món + khẩu
 * phần sẽ cập nhật số liệu mới nhất thay vì tạo bản trùng.
 */
// Một món con trong bữa mẫu (kind='meal'): cùng cấu trúc với mealItemSchema.
const favoriteItemSchema = new mongoose.Schema(
  {
    name: { type: String, required: true, trim: true, maxlength: 160 },
    portion: { type: String, default: '', trim: true, maxlength: 120 },
    grams: { type: Number, default: null },
    calories: { type: Number, default: 0 },
    proteinG: { type: Number, default: 0 },
    carbsG: { type: Number, default: 0 },
    fatG: { type: Number, default: 0 },
  },
  { _id: false },
);

const foodFavoriteSchema = new mongoose.Schema(
  {
    userId: { type: mongoose.Schema.Types.ObjectId, ref: 'User', required: true, index: true },
    // 'dish' = một món lẻ kèm khẩu phần; 'meal' = cả một bữa gồm nhiều món con.
    kind: { type: String, enum: ['dish', 'meal'], default: 'dish' },
    items: { type: [favoriteItemSchema], default: [] },
    name: { type: String, required: true, trim: true, maxlength: 160 },
    portion: { type: String, default: '', trim: true, maxlength: 120 },
    grams: { type: Number, default: null },
    calories: { type: Number, default: 0 },
    proteinG: { type: Number, default: 0 },
    carbsG: { type: Number, default: 0 },
    fatG: { type: Number, default: 0 },
    source: { type: String, enum: ['ai', 'manual', 'barcode'], default: 'manual' },
    useCount: { type: Number, default: 0 },
    lastUsedAt: { type: Date, default: Date.now },
  },
  { timestamps: true },
);

foodFavoriteSchema.index({ userId: 1, name: 1, portion: 1 }, { unique: true });

export const FoodFavorite = mongoose.model('FoodFavorite', foodFavoriteSchema);
