//! Chuan hoa + kiem tra ma vach va chuan hoa san pham Open Food Facts (port tu foods/gtin.js).

use serde::Serialize;
use serde_json::Value;

use crate::calc::engine::round;

pub fn normalize_gtin(input: &str) -> String {
    input.chars().filter(|c| c.is_ascii_digit()).collect()
}

pub fn is_valid_gtin_checksum(code: &str) -> bool {
    let digits = normalize_gtin(code);
    if ![8usize, 12, 13, 14].contains(&digits.len()) {
        return false;
    }
    let bytes = digits.as_bytes();
    let mut sum: u32 = 0;
    for i in 0..digits.len() - 1 {
        let d = (bytes[digits.len() - 2 - i] - b'0') as u32;
        sum += d * if i % 2 == 0 { 3 } else { 1 };
    }
    let expected = (10 - (sum % 10)) % 10;
    expected == (bytes[digits.len() - 1] - b'0') as u32
}

#[derive(Debug, Clone, PartialEq)]
pub struct GtinValidation {
    pub ok: bool,
    pub code: String,
    pub message: String,
}

pub fn validate_gtin(input: &str) -> GtinValidation {
    let code = normalize_gtin(input);
    if code.is_empty() {
        return GtinValidation {
            ok: false,
            code,
            message: "Chưa có mã vạch.".to_string(),
        };
    }
    if ![8usize, 12, 13, 14].contains(&code.len()) {
        return GtinValidation {
            ok: false,
            code,
            message: "Mã vạch thường có 8, 12, 13 hoặc 14 chữ số.".to_string(),
        };
    }
    if !is_valid_gtin_checksum(&code) {
        return GtinValidation {
            ok: false,
            code,
            message: "Mã vạch không đúng số kiểm tra — thử quét lại hoặc gõ kỹ hơn.".to_string(),
        };
    }
    GtinValidation {
        ok: true,
        code,
        message: String::new(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AmountUnit {
    pub amount: f64,
    pub unit: String,
}

fn parse_amount_unit(text: &str) -> Option<AmountUnit> {
    let lower = text.to_lowercase();
    let bytes: Vec<char> = lower.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == '.' || bytes[i] == ',') {
            i += 1;
        }
        let num_str: String = bytes[start..i].iter().collect::<String>().replace(',', ".");
        // Bo qua dau cham cuoi (khong phai so thap phan)
        let num_str = num_str.trim_end_matches('.');
        let amount: f64 = num_str.parse().ok()?;
        let mut j = i;
        while j < bytes.len() && bytes[j] == ' ' {
            j += 1;
        }
        let rest: String = bytes[j..].iter().collect();
        let units = ["kg", "ml", "cl", "g", "l"];
        let mut matched: Option<&str> = None;
        for unit in units {
            if rest.starts_with(unit) {
                let after = rest.strip_prefix(unit).and_then(|r| r.chars().next());
                if after.map(|c| !c.is_alphabetic()).unwrap_or(true) {
                    matched = Some(unit);
                    break;
                }
            }
        }
        let Some(unit) = matched else {
            continue;
        };
        if !amount.is_finite() || amount <= 0.0 {
            return None;
        }
        return Some(match unit {
            "kg" => AmountUnit {
                amount: amount * 1000.0,
                unit: "g".to_string(),
            },
            "cl" => AmountUnit {
                amount: amount * 10.0,
                unit: "ml".to_string(),
            },
            "l" => AmountUnit {
                amount: amount * 1000.0,
                unit: "ml".to_string(),
            },
            other => AmountUnit {
                amount,
                unit: other.to_string(),
            },
        });
    }
    None
}

pub fn parse_quantity(text: &str) -> Option<AmountUnit> {
    parse_amount_unit(text)
}

pub fn parse_serving(product: &Value) -> Option<AmountUnit> {
    let from_text = product
        .get("serving_size")
        .and_then(|v| v.as_str())
        .and_then(parse_amount_unit)
        .or_else(|| {
            product
                .get("serving_size_imported")
                .and_then(|v| v.as_str())
                .and_then(parse_amount_unit)
        });
    if from_text.is_some() {
        return from_text;
    }
    let grams = product.get("serving_quantity").and_then(|v| v.as_f64());
    match grams {
        Some(g) if g.is_finite() && g > 0.0 => Some(AmountUnit {
            amount: g,
            unit: "g".to_string(),
        }),
        _ => None,
    }
}

fn round1_or_none(v: Option<f64>) -> Option<f64> {
    match v {
        Some(x) if x.is_finite() => Some(round(x, 1)),
        _ => None,
    }
}

fn energy_kcal_per_100g(nutriments: &serde_json::Map<String, Value>) -> Option<f64> {
    let kcal = nutriments.get("energy-kcal_100g").and_then(|v| v.as_f64());
    if let Some(k) = kcal {
        if k >= 0.0 {
            return round1_or_none(Some(k));
        }
    }
    let kj = nutriments.get("energy_100g").and_then(|v| v.as_f64());
    if let Some(k) = kj {
        if k >= 0.0 {
            return round1_or_none(Some(k / 4.184));
        }
    }
    let value = nutriments.get("energy_value").and_then(|v| v.as_f64());
    let unit = nutriments
        .get("energy_unit")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_lowercase();
    if let Some(v) = value {
        if v.is_finite() && v >= 0.0 && unit == "kj" {
            return round1_or_none(Some(v / 4.184));
        }
        if v.is_finite() && v >= 0.0 && unit == "kcal" {
            return round1_or_none(Some(v));
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Per100g {
    pub kcal: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NormalizedProduct {
    pub found: bool,
    pub source: String,
    pub gtin: String,
    pub name: String,
    pub brand: String,
    pub image_url: String,
    pub quantity_text: String,
    pub quantity_grams: Option<f64>,
    pub serving: Option<AmountUnit>,
    pub per100g: Per100g,
}

pub fn normalize_open_food_facts_product(product: &Value, gtin: &str) -> Option<NormalizedProduct> {
    let obj = product.as_object()?;
    let nutriments = obj
        .get("nutriments")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    let kcal = energy_kcal_per_100g(&nutriments)?;
    let name = obj
        .get("product_name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            obj.get("generic_name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
        })
        .map(|s| s.trim().to_string())?;
    let quantity = obj
        .get("quantity")
        .and_then(|v| v.as_str())
        .and_then(parse_amount_unit);
    let num_or_zero = |key: &str| -> f64 {
        round1_or_none(nutriments.get(key).and_then(|v| v.as_f64())).unwrap_or(0.0)
    };
    Some(NormalizedProduct {
        found: true,
        source: "openfoodfacts".to_string(),
        gtin: gtin.to_string(),
        name,
        brand: obj
            .get("brands")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .split(',')
            .next()
            .unwrap_or("")
            .trim()
            .to_string(),
        image_url: obj
            .get("image_front_url")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .or_else(|| obj.get("image_small_url").and_then(|v| v.as_str()))
            .unwrap_or("")
            .to_string(),
        quantity_text: obj
            .get("quantity")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string(),
        quantity_grams: quantity
            .as_ref()
            .filter(|q| q.unit == "g")
            .map(|q| q.amount),
        serving: parse_serving(product),
        per100g: Per100g {
            kcal,
            protein_g: num_or_zero("proteins_100g"),
            carbs_g: num_or_zero("carbohydrates_100g"),
            fat_g: num_or_zero("fat_100g"),
        },
    })
}
