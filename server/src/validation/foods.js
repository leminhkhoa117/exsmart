import { z } from 'zod';

const foodFavoriteItemSchema = z
  .object({
    name: z.string().trim().min(1, 'Tên món không được để trống').max(160),
    portion: z.string().trim().max(120).default(''),
    grams: z.coerce.number().min(0).max(5000).nullable().optional().default(null),
    calories: z.coerce.number().min(0).max(5000).default(0),
    proteinG: z.coerce.number().min(0).max(500).default(0),
    carbsG: z.coerce.number().min(0).max(1000).default(0),
    fatG: z.coerce.number().min(0).max(500).default(0),
  })
  .strict();

// Giới hạn số học giống mealItemSchema để một món lưu lại luôn lưu được thành bữa.
export const foodFavoriteSchema = z
  .object({
    name: z.string().trim().min(1, 'Tên món không được để trống').max(160),
    portion: z.string().trim().max(120).default(''),
    grams: z.coerce.number().min(0).max(5000).nullable().optional().default(null),
    calories: z.coerce.number().min(0).max(5000).default(0),
    proteinG: z.coerce.number().min(0).max(500).default(0),
    carbsG: z.coerce.number().min(0).max(1000).default(0),
    fatG: z.coerce.number().min(0).max(500).default(0),
    source: z.enum(['ai', 'manual', 'barcode']).default('manual'),
    kind: z.enum(['dish', 'meal']).default('dish'),
    items: z.array(foodFavoriteItemSchema).max(30).default([]),
  })
  .strict()
  .superRefine((data, ctx) => {
    if (data.kind === 'meal' && data.items.length === 0) {
      ctx.addIssue({
        code: 'custom',
        path: ['items'],
        message: 'Bữa mẫu cần ít nhất 1 món.',
      });
    }
  });
