//! Helper dung chung cho integration test S6: fake AI/research loopback + setup + call helpers.
#![allow(dead_code)]

use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    body::Body,
    extract::{Path, Query},
    http::{HeaderMap, Request, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use mongodb::Database;
use serde_json::{json, Value};
use tower::ServiceExt;

use exsmart_server::{
    app::{build_app, AppState},
    config::Config,
    db,
};

pub fn unique_email(prefix: &str) -> String {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{prefix}-{ms}@example.com")
}

pub async fn setup(extra: &[(&str, &str)]) -> (AppState, Router, Database) {
    let uri = std::env::var("TEST_MONGO_URI")
        .unwrap_or_else(|_| "mongodb://127.0.0.1:27018/exsmart-test?replicaSet=rs0".to_string());
    let database = db::connect(&uri)
        .await
        .unwrap_or_else(|e| panic!("khong ket noi duoc Mongo test ({uri}): {e}"));
    db::ensure_indexes(&database).await.expect("ensure indexes");
    let _ = db::apply_validators(&database).await;
    let mut env: HashMap<String, String> = HashMap::new();
    let mut insert = |k: &str, v: &str| {
        env.insert(k.to_string(), v.to_string());
    };
    insert("NODE_ENV", "test");
    insert("JWT_ACCESS_SECRET", "test-access-secret-0123456789");
    insert("JWT_REFRESH_SECRET", "test-refresh-secret-0123456789");
    insert("AI_API_KEY", "test-ai-key");
    insert("AI_MODEL", "fake-model");
    insert("AI_VISION_MODEL", "fake-vision");
    insert("AI_TIMEOUT_MS", "8000");
    insert("RESEARCH_ALLOW_PRIVATE_URLS", "true");
    for (k, v) in extra {
        insert(k, v);
    }
    let cfg = Config::from_map(&env).expect("config test hop le");
    let state = AppState::new(Arc::new(cfg), Some(database.clone()));
    let app = build_app(state.clone());
    (state, app, database)
}

fn cookies_from(headers: &HeaderMap) -> String {
    headers
        .get_all("set-cookie")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .map(|s| s.split(';').next().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty() && !s.ends_with('='))
        .collect::<Vec<_>>()
        .join("; ")
}

pub async fn call_raw(
    app: &Router,
    method: &str,
    path: &str,
    cookie: Option<&str>,
    body: Option<Body>,
    content_type: Option<&str>,
) -> (StatusCode, HeaderMap, Vec<u8>) {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("x-requested-with", "XMLHttpRequest");
    if let Some(c) = cookie {
        builder = builder.header("cookie", c);
    }
    if let Some(ct) = content_type {
        builder = builder.header("content-type", ct);
    }
    let req = builder
        .body(body.unwrap_or_else(Body::empty))
        .expect("build request");
    let res = app.clone().oneshot(req).await.expect("oneshot");
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("read body")
        .to_vec();
    (status, headers, bytes)
}

pub async fn call(
    app: &Router,
    method: &str,
    path: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, HeaderMap, Value) {
    let (body_bytes, ct) = match &body {
        Some(v) => (
            Some(Body::from(serde_json::to_vec(v).unwrap())),
            Some("application/json"),
        ),
        None => (None, None),
    };
    let (status, headers, bytes) = call_raw(app, method, path, cookie, body_bytes, ct).await;
    let value: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, headers, value)
}

pub async fn call_text(
    app: &Router,
    method: &str,
    path: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, HeaderMap, String) {
    let (body_bytes, ct) = match &body {
        Some(v) => (
            Some(Body::from(serde_json::to_vec(v).unwrap())),
            Some("application/json"),
        ),
        None => (None, None),
    };
    let (status, headers, bytes) = call_raw(app, method, path, cookie, body_bytes, ct).await;
    (status, headers, String::from_utf8_lossy(&bytes).to_string())
}

pub struct MultiPart {
    pub name: String,
    pub filename: Option<String>,
    pub content_type: Option<String>,
    pub data: Vec<u8>,
}

pub fn build_multipart(parts: &[MultiPart]) -> (Vec<u8>, String) {
    let boundary = "----exsmart-test-boundary-9f3a";
    let mut body: Vec<u8> = Vec::new();
    for part in parts {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        let mut disposition = format!("Content-Disposition: form-data; name=\"{}\"", part.name);
        if let Some(filename) = &part.filename {
            disposition.push_str(&format!("; filename=\"{filename}\""));
        }
        disposition.push_str("\r\n");
        body.extend_from_slice(disposition.as_bytes());
        if let Some(ct) = &part.content_type {
            body.extend_from_slice(format!("Content-Type: {ct}\r\n").as_bytes());
        }
        body.extend_from_slice(b"\r\n");
        body.extend_from_slice(&part.data);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (body, format!("multipart/form-data; boundary={boundary}"))
}

pub async fn call_multipart(
    app: &Router,
    path: &str,
    cookie: &str,
    parts: &[MultiPart],
) -> (StatusCode, HeaderMap, Value) {
    let (bytes, ct) = build_multipart(parts);
    let (status, headers, raw) = call_raw(
        app,
        "POST",
        path,
        Some(cookie),
        Some(Body::from(bytes)),
        Some(&ct),
    )
    .await;
    let value: Value = if raw.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&raw).unwrap_or(Value::Null)
    };
    (status, headers, value)
}

pub async fn register(app: &Router, email: &str) -> String {
    let (status, headers, body) = call(
        app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": email, "password": "StrongPass987", "name": "Lan Anh", "remember": true })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "register: {body}");
    cookies_from(&headers)
}

pub fn long_text() -> String {
    let para = "Nghiên cứu này cho thấy việc tăng tải dần giúp tăng 12% sức mạnh cơ bắp sau tám tuần tập luyện đều đặn ở những người tập lâu năm. Chương trình can thiệp kéo dài tám tuần với ba buổi mỗi tuần. ";
    let mut text = para.repeat(45);
    text.push_str(" In conclusion, tăng tải dần là chiến lược hiệu quả. Limitations: mẫu còn nhỏ và thời gian theo dõi ngắn.");
    text
}

pub async fn create_ready_summary(app: &Router, cookie: &str, text: &str) -> String {
    let (status, _, body) = call(
        app,
        "POST",
        "/api/summaries",
        Some(cookie),
        Some(json!({ "text": text })),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "create summary: {body}");
    let id = body["data"]["summary"]["_id"]
        .as_str()
        .expect("summary id")
        .to_string();
    wait_ready(app, cookie, &id).await;
    id
}

pub async fn wait_ready(app: &Router, cookie: &str, id: &str) {
    for _ in 0..=100 {
        let (status, _, body) = call(
            app,
            "GET",
            &format!("/api/summaries/{id}"),
            Some(cookie),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "poll summary: {body}");
        if body["data"]["summary"]["status"] == "ready" {
            return;
        }
        if body["data"]["summary"]["status"] == "failed" {
            panic!("summary failed: {body}");
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("summary khong ready sau 10s");
}

pub fn minimal_pdf(page_text: &str) -> Vec<u8> {
    let content = format!("BT /F1 12 Tf 50 750 Td ({page_text}) Tj ET");
    let mut objects: Vec<String> = Vec::new();
    objects.push("<< /Type /Catalog /Pages 2 0 R >>".to_string());
    objects.push("<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string());
    objects.push("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string());
    objects.push(format!(
        "<< /Length {} >>\nstream\n{}\nendstream",
        content.len(),
        content
    ));
    objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string());
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets: Vec<usize> = Vec::new();
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.push_str(&format!("{} 0 obj\n{}\nendobj\n", i + 1, obj));
    }
    let xref_start = out.len();
    out.push_str(&format!("xref\n0 {}\n", objects.len() + 1));
    out.push_str("0000000000 65535 f \n");
    for offset in &offsets {
        out.push_str(&format!("{offset:010} 00000 n \n"));
    }
    out.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF",
        objects.len() + 1,
        xref_start
    ));
    out.into_bytes()
}

pub const PNG_1X1_B64: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8Xw8AAwMCAO+ip1sAAAAASUVORK5CYII=";

pub fn png_1x1() -> Vec<u8> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    STANDARD.decode(PNG_1X1_B64).expect("decode png test")
}

fn extract_json_array_after(text: &str, marker: &str) -> Option<Value> {
    let start = text.find(marker)? + marker.len();
    let slice = &text[start..];
    let open = slice.find('[')?;
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    for (idx, ch) in slice[open..].char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '[' | '{' => depth += 1,
            ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return serde_json::from_str(&slice[open..=open + idx]).ok();
                }
            }
            _ => {}
        }
    }
    None
}

fn extract_number_after(text: &str, marker: &str) -> Option<f64> {
    let start = text.find(marker)? + marker.len();
    let tail = text[start..].trim_start();
    let digits: String = tail
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    digits.parse::<f64>().ok()
}

fn facts_json() -> Value {
    json!({
        "metadata": {
            "title": { "value": "Bài báo giả lập OA", "page": 1, "quote": "tăng 12%" },
            "authors": [{ "value": "Nguyễn A", "page": 1, "quote": "Nguyễn A" }],
            "year": { "value": "2024", "page": 1, "quote": "2024" },
            "journal": { "value": "Tạp chí Thể thao", "page": 1, "quote": "Tạp chí Thể thao" },
            "volume": { "value": "1", "page": 1, "quote": "" },
            "issue": { "value": "2", "page": 1, "quote": "" },
            "pages": { "value": "10-20", "page": 1, "quote": "" },
            "doi": { "value": "10.1000/test.1", "page": 1, "quote": "10.1000/test.1" },
        },
        "study": {
            "design": { "value": "Thử nghiệm ngẫu nhiên có đối chứng", "page": 1, "quote": "Thử nghiệm ngẫu nhiên" },
            "participants": { "n": 24, "description": { "value": "24 người tập lâu năm", "page": 1, "quote": "24 người" } },
            "intervention": { "value": "Tăng tải dần", "page": 1, "quote": "tăng tải dần" },
            "device": { "value": "", "page": 0, "quote": "" },
            "comparator": { "value": "Nhóm đối chứng", "page": 1, "quote": "đối chứng" },
            "outcomes": [{ "value": "Sức mạnh 1RM", "page": 1, "quote": "1RM" }],
            "measurement": { "value": "Đo 1RM", "page": 1, "quote": "1RM" },
            "setting": { "value": "Phòng tập", "page": 1, "quote": "Phòng tập" },
            "duration": { "value": "8 tuần", "page": 1, "quote": "8 tuần" },
            "failureCriteria": { "value": "", "page": 0, "quote": "" },
        },
        "results": [
            { "id": "r1", "outcome": "Sức mạnh", "arms": [{ "name": "Nhóm tăng tải", "value": "tăng 12%", "n": 12 }, { "name": "Nhóm đối chứng", "value": "tăng 2%", "n": 12 }], "p": "0,03", "d": "0,8", "ci": "", "note": "Tăng 12% sức mạnh", "page": 1, "quote": "tăng 12%" }
        ],
        "authors": {
            "conclusion": { "value": "Tăng tải dần giúp cải thiện sức mạnh", "page": 2, "quote": "cải thiện sức mạnh" },
            "interpretations": [],
            "applications": [],
            "limitations": [{ "value": "Mẫu còn nhỏ", "page": 2, "quote": "mẫu còn nhỏ" }],
            "benefitSignals": [],
        },
        "sections": { "introduction": true, "methods": true, "results": true, "conclusion": true, "limitations": true },
        "glossaryCandidates": [],
    })
}

fn writer_json() -> Value {
    serde_json::from_str(r##"{
  "metadata": {
    "title": "B?i b?o gi? l?p OA",
    "authors": [
      "Nguy?n A"
    ],
    "year": 2024,
    "journal": "T?p ch? Th? thao",
    "volume": "1",
    "issue": "2",
    "pages": "10-20",
    "doi": "10.1000/test.1"
  },
  "tldr": "??y l? th? nghi?m ng?u nhi?n c? ??i ch?ng tr?n 24 ng??i t?p l?u n?m, ???c chia th?nh hai nh?m ?? so s?nh li?u t?ng t?i d?n m?i tu?n c? hi?u qu? h?n gi? nguy?n t?i hay kh?ng. Nh?m can thi?p ?i?u ch?nh t?i t?p nh? m?i tu?n d?a tr?n kh? n?ng ho?n th?nh k? thu?t, trong khi nh?m ??i ch?ng ti?p t?c duy tr? m?c t?i ban ??u trong su?t t?m tu?n. K?t qu? ch?nh cho th?y sau t?m tu?n, nh?m t?ng t?i d?n t?ng 12% s?c m?nh so v?i nh?m ??i ch?ng, t??ng ?ng v?i m?c c?i thi?n r? r?t tr?n ch? s? s?c m?nh t?i ?a. Kh?c bi?t gi?a hai nh?m c? ? ngh?a th?ng k? v?i p = 0.03 v? ?? l?n ?nh h??ng ? m?c l?n (d = 0.8), cho th?y vi?c t?ng t?i c? h? th?ng c? th? t?o ra l?i th? th?c s? ch? kh?ng ch? l? dao ??ng ng?u nhi?n. Tuy nhi?n, c? m?u ch? g?m 24 ng??i t?p l?u n?m n?n ?? ch?c ch?n c?a b?ng ch?ng ???c ??nh gi? ? m?c v?a ph?i; k?t qu? ch?a th? kh?ng ??nh ch?c ch?n cho m?i nh?m ??i t??ng. Gi?i h?n ch?nh c?a nghi?n c?u l? th?i gian theo d?i ng?n v? m?u c?n nh?, v? v?y c?n th?n tr?ng khi suy r?ng sang ng??i m?i t?p ho?c c?c b?i c?nh hu?n luy?n kh?c. Trong th?c h?nh, hu?n luy?n vi?n c? th? ?p d?ng nguy?n t?c t?ng t?i d?n m?i tu?n cho ng??i t?p l?u n?m, ??ng th?i theo d?i k? thu?t ??ng t?c, m?c ?? h?i ph?c v? ph?n h?i c?a h?c vi?n ?? ?i?u ch?nh ph? h?p. N?u xu?t hi?n ?au b?t th??ng ho?c k? thu?t suy gi?m, n?n t?m gi? nguy?n t?i thay v? ti?p t?c t?ng. B?ng ch?ng hi?n t?i ?ng h? vi?c l?p k? ho?ch t?ng t?i c? ki?m so?t nh? m?t chi?n l??c ??n gi?n, d? ?p d?ng v? c? c? s? th?c nghi?m, nh?ng kh?ng n?n xem ??y l? y?u t? duy nh?t quy?t ??nh th?nh t?ch.",
  "researchQuestion": "T?ng t?i d?n c? hi?u qu? h?n gi? nguy?n t?i ??i v?i s?c m?nh 1RM ? ng??i t?p l?u n?m hay kh?ng?",
  "whyStudy": "Ng??i t?p l?u n?m th??ng ??ng tr??c l?a ch?n t?ng t?i m?i tu?n hay gi? nguy?n t?i; b?i so s?nh tr?c ti?p hai c?ch l?m n?y.",
  "studyType": "Th? nghi?m ng?u nhi?n c? ??i ch?ng",
  "evidenceLevel": {
    "level": 2,
    "explanation": "Th? nghi?m ng?u nhi?n c? ??i ch?ng v?i hai nh?m song song."
  },
  "evidenceAxes": {
    "design": {
      "rating": "cao",
      "reason": "Thi?t k? th? nghi?m ng?u nhi?n c? ??i ch?ng gi?p so s?nh hai nh?m c?ng b?ng h?n."
    },
    "certainty": {
      "rating": "v?a",
      "reason": "C? m?u nh? v? th?i gian theo d?i ng?n n?n ?? ch?c ch?n ch?a cao."
    },
    "relevance": {
      "rating": "cao",
      "reason": "??i t??ng l? ng??i t?p l?u n?m, g?n v?i b?i c?nh hu?n luy?n th?c t?."
    }
  },
  "participants": {
    "n": 24,
    "description": "24 ng??i t?p l?u n?m t?i ph?ng t?p, chia th?nh hai nh?m."
  },
  "design": "Th? nghi?m ng?u nhi?n c? ??i ch?ng hai nh?m song song.",
  "intervention": "Nh?m can thi?p t?ng t?i d?n m?i tu?n theo kh? n?ng ho?n th?nh k? thu?t.",
  "outcomes": "S?c m?nh t?i ?a ???c ??nh gi? b?ng 1RM tr??c v? sau t?m tu?n.",
  "measurementNote": "1RM ???c ?o tr??c v? sau can thi?p ?? so s?nh m?c thay ??i gi?a hai nh?m.",
  "resultsOverview": "Sau t?m tu?n, nh?m t?ng t?i d?n c?i thi?n s?c m?nh nhi?u h?n nh?m gi? nguy?n t?i.",
  "mainResults": [
    {
      "finding": "Sau t?m tu?n, nh?m t?ng t?i d?n t?ng 12% s?c m?nh so v?i nh?m ??i ch?ng.",
      "numbers": "t?ng 12%, p=0,03, d=0,8",
      "plainMeaning": "Th?m t?i nh? m?i tu?n hi?u qu? h?n gi? nguy?n",
      "certainty": {
        "rating": "v?a",
        "reason": "M?u nh?"
      },
      "claimType": "data",
      "page": 1,
      "quote": "t?ng 12%"
    }
  ],
  "secondaryResults": [],
  "figures": [],
  "quickRead": {
    "lines": [
      "Nghi?n c?u so s?nh t?ng t?i d?n m?i tu?n v?i gi? nguy?n t?i ? 24 ng??i t?p l?u n?m.",
      "Sau t?m tu?n, nh?m t?ng t?i d?n ??t m?c t?ng 12% s?c m?nh.",
      "Kh?c bi?t c? ? ngh?a th?ng k? v?i p = 0.03 v? ?? l?n ?nh h??ng d = 0.8.",
      "C? m?u nh? v? th?i gian theo d?i ng?n n?n c?n th?n tr?ng khi suy r?ng.",
      "C?n theo d?i k? thu?t v? h?i ph?c khi ?p d?ng t?ng t?i d?n."
    ],
    "readyForPt": "C? th? d?ng ?? t? v?n th?n tr?ng cho ng??i t?p l?u n?m v? theo d?i ph?n h?i t?ng h?c vi?n."
  },
  "mechanism": {
    "summary": "C? th? th?ch ?ng khi t?i t?ng d?n",
    "steps": [
      "T?ng t?i nh? m?i tu?n"
    ],
    "whyWeightStaysStill": "",
    "analogy": ""
  },
  "authorsConclusion": "T?ng t?i d?n gi?p c?i thi?n s?c m?nh",
  "authorsView": {
    "conclusion": "T?ng t?i d?n gi?p c?i thi?n s?c m?nh",
    "interpretations": [],
    "applications": []
  },
  "conclusion": {
    "summary": "T?ng t?i d?n hi?u qu? h?n gi? nguy?n t?i trong vi?c c?i thi?n s?c m?nh.",
    "points": [
      "T?ng 12% s?c m?nh",
      "Theo d?i k? thu?t khi t?ng t?i",
      "C?n th?m nghi?n c?u v?i m?u l?n h?n",
      "Kh?ng n?n ?p d?ng m?y m?c cho ng??i m?i t?p"
    ]
  },
  "limitations": [
    "M?u c?n nh?"
  ],
  "limitationsStructured": {
    "authors": [
      "M?u c?n nh?"
    ],
    "ai": [
      "Th?i gian theo d?i ng?n n?n ch?a r? hi?u qu? d?i h?n."
    ]
  },
  "conflictOfInterest": "Kh?ng n?u trong b?i",
  "benefitSignals": {
    "statement": "Kh?ng n?u trong b?i",
    "flags": []
  },
  "practicalTakeaways": [
    "T?ng t?i d?n m?i tu?n cho ng??i t?p l?u n?m khi k? thu?t c?n ?n ??nh.",
    "Theo d?i k? thu?t ??ng t?c v? m?c ?? h?i ph?c sau m?i bu?i t?p.",
    "Ghi l?i t?i t?p v? 1RM ?? ??nh gi? ti?n b? theo t?ng tu?n.",
    "T?m gi? nguy?n t?i n?u xu?t hi?n ?au b?t th??ng ho?c k? thu?t suy gi?m.",
    "Gi?i th?ch cho h?c vi?n r?ng ??y l? b?ng ch?ng t? m?t nghi?n c?u nh?."
  ],
  "application": {
    "supported": [
      "T?ng t?i d?n m?i tu?n cho ng??i t?p l?u n?m khi k? thu?t ?n ??nh."
    ],
    "hypothesis": [
      "L?i ?ch c? th? l?n h?n ? ng??i c? kinh nghi?m t?p cao h?n."
    ],
    "notYet": [
      "Ch?a n?n ?p d?ng m?y m?c cho ng??i m?i t?p ho?c ng??i ?ang ?au."
    ],
    "unanswered": [
      "Nghi?n c?u ch?a tr? l?i hi?u qu? d?i h?n tr?n nhi?u nh?m ??i t??ng."
    ],
    "notApplicableTo": "Ng??i m?i t?p ch?a th?nh th?o k? thu?t."
  },
  "whoItDoesNotApplyTo": "Ng??i m?i t?p ch?a th?nh th?o k? thu?t",
  "selfCheck": [
    {
      "question": "T?ng bao nhi?u ph?n tr?m s?c m?nh ? nh?m can thi?p?",
      "answer": "Nh?m t?ng t?i d?n t?ng 12% s?c m?nh so v?i nh?m ??i ch?ng."
    },
    {
      "question": "V? sao ch?a th? kh?ng ??nh ch?c ch?n cho m?i ng??i?",
      "answer": "V? c? m?u ch? c? 24 ng??i v? th?i gian theo d?i ng?n n?n ?? ch?c ch?n ch? ? m?c v?a ph?i."
    },
    {
      "question": "C?n theo d?i g? khi t?ng t?i d?n?",
      "answer": "C?n theo d?i k? thu?t ??ng t?c, m?c ?? h?i ph?c v? ph?n h?i c?a h?c vi?n ?? ?i?u ch?nh ph? h?p."
    }
  ],
  "glossary": [
    {
      "en": "Progressive overload",
      "vi": "T?ng t?i d?n",
      "explanation": "L? c?ch t?ng d?n y?u c?u t?p luy?n theo th?i gian; trong b?i l? t?ng t?i m?i tu?n ? nh?m can thi?p.",
      "example": "T?ng th?m t?i nh? m?i tu?n khi k? thu?t c?n ?n ??nh.",
      "aliases": []
    },
    {
      "en": "RCT",
      "vi": "Th? nghi?m ng?u nhi?n c? ??i ch?ng",
      "explanation": "Thi?t k? chia ng??i tham gia v?o nh?m can thi?p ho?c ??i ch?ng b?ng c?ch ng?u nhi?n ?? gi?m thi?n l?ch.",
      "example": "M?t th? nghi?m so s?nh hai ch??ng tr?nh t?p v?i ph?n nh?m ng?u nhi?n.",
      "aliases": []
    },
    {
      "en": "1RM",
      "vi": "M?c t? t?i ?a cho m?t l?n l?p",
      "explanation": "L? m?c t? n?ng nh?t m? m?t ng??i c? th? n?ng ??ng k? thu?t ??ng m?t l?n.",
      "example": "D?ng b?i squat ?? ??c t?nh 1RM ph?c v? t?nh to?n gi?o ?n.",
      "aliases": []
    },
    {
      "en": "p-value",
      "vi": "Gi? tr? p",
      "explanation": "X?c su?t quan s?t ???c kh?c bi?t ?t nh?t b?ng k?t qu? hi?n t?i n?u th?c t? kh?ng c? kh?c bi?t.",
      "example": "p = 0.03 cho th?y kh? n?ng kh?c bi?t ch? do ng?u nhi?n l? th?p theo ng??ng quy ??c.",
      "aliases": []
    },
    {
      "en": "Effect size (d)",
      "vi": "?? l?n ?nh h??ng",
      "explanation": "Ch? m?c ?? kh?c bi?t gi?a hai nh?m t?nh theo ??n v? ?? l?ch chu?n, kh?ng ph? thu?c c? m?u.",
      "example": "d = 0.8 th??ng ???c xem l? hi?u ?ng l?n trong nghi?n c?u t?p luy?n.",
      "aliases": []
    },
    {
      "en": "KTC 95%",
      "vi": "Kho?ng tin c?y 95%",
      "explanation": "L? kho?ng gi? tr? h?p l? cho hi?u qu? th?t v?i ?? tin c?y 95%; kho?ng c?ng h?p th? ??c l??ng c?ng ch?nh x?c.",
      "example": "N?u kho?ng tin c?y kh?ng ch?a m?c kh?ng kh?c bi?t, k?t qu? th??ng ???c xem l? c? ? ngh?a th?ng k?.",
      "aliases": []
    },
    {
      "en": "Training volume",
      "vi": "Kh?i l??ng t?p",
      "explanation": "L? t?ng l??ng c?ng vi?c trong m?t bu?i ho?c m?t tu?n, th??ng t?nh b?ng s? hi?p nh?n s? l?n l?p.",
      "example": "T?ng s? hi?p m?i tu?n l? m?t c?ch ?i?u ch?nh kh?i l??ng t?p.",
      "aliases": []
    },
    {
      "en": "Hypertrophy",
      "vi": "Ph? ??i c?",
      "explanation": "L? s? t?ng k?ch th??c c?a s?i c? sau th?i gian t?p luy?n ?? t?i v? ?? dinh d??ng.",
      "example": "M?c ti?u ph? ??i th??ng ?i k?m theo d?i s? ?o v?ng tay v? h?nh ?nh ti?n ??.",
      "aliases": []
    },
    {
      "en": "Deload",
      "vi": "Tu?n gi?m t?i",
      "explanation": "L? giai ?o?n ch? ??ng gi?m kh?i l??ng ho?c c??ng ?? ?? h? tr? h?i ph?c sau c?c tu?n t?p n?ng.",
      "example": "Sau b?n tu?n t?ng t?i li?n t?c, h?c vi?n c? th? th?c hi?n m?t tu?n gi?m t?i.",
      "aliases": []
    },
    {
      "en": "Rest interval",
      "vi": "Th?i gian ngh?",
      "explanation": "L? kho?ng ngh? gi?a c?c hi?p, ?nh h??ng tr?c ti?p ??n kh? n?ng duy tr? ch?t l??ng k? thu?t v? t?ng kh?i l??ng.",
      "example": "Ngh? hai ph?t gi?a c?c hi?p squat gi?p gi? ???c l?c n?ng ?n ??nh h?n.",
      "aliases": []
    },
    {
      "en": "Supervision",
      "vi": "Gi?m s?t k? thu?t",
      "explanation": "L? vi?c hu?n luy?n vi?n theo d?i v? ?i?u ch?nh ??ng t?c tr?c ti?p trong bu?i t?p.",
      "example": "Gi?m s?t k? thu?t gi?p ph?t hi?n s?m vi?c g?ng ng??i ho?c l?ch kh?p khi t?ng t?i.",
      "aliases": []
    },
    {
      "en": "Sample size",
      "vi": "C? m?u",
      "explanation": "L? s? ng??i tham gia trong nghi?n c?u; c? m?u nh? l?m t?ng b?t ??nh v? gi?m kh? n?ng ph?t hi?n kh?c bi?t th?t.",
      "example": "Nghi?n c?u tr?n 24 ng??i ???c xem l? c? m?u nh? n?n c?n th?n tr?ng khi suy r?ng.",
      "aliases": []
    }
  ],
  "confidence": {
    "basedOn": "fulltext",
    "missingInfo": []
  }
}"##).expect("writer fixture json")
}

fn quiz_json() -> Value {
    json!({
        "title": "Quiz mẫu",
        "questions": (0..5).map(|i| json!({
            "question": format!("Câu hỏi mẫu {}?", i + 1),
            "options": ["A", "B", "C", "D"],
            "correctIndex": 0,
            "explanation": "Đáp án A đúng theo tài liệu.",
        })).collect::<Vec<_>>(),
    })
}

fn meal_plan_json(prompt: &str) -> String {
    let target_cal = extract_number_after(prompt, "\"calories\":").unwrap_or(2100.0);
    let meals_per_day = extract_number_after(prompt, "\"mealsPerDay\":").unwrap_or(3.0) as usize;
    let per_meal_cal = (target_cal / meals_per_day.max(1) as f64).floor();
    let meal_types = ["breakfast", "lunch", "dinner", "snack", "snack"];
    let mut days: Vec<Value> = Vec::new();
    for d in 0..7 {
        let mut meals: Vec<Value> = Vec::new();
        for m in 0..meals_per_day.min(5) {
            meals.push(json!({
                "type": meal_types[m.min(meal_types.len() - 1)],
                "name": "Bữa mẫu",
                "foods": [{ "name": "Món mẫu", "portion": "100 g", "calories": per_meal_cal, "proteinG": 30, "carbsG": 10, "fatG": 5 }],
            }));
        }
        days.push(json!({ "label": format!("Ngày {}", d + 1), "meals": meals }));
    }
    serde_json::to_string(&json!({
        "name": "Thực đơn mẫu",
        "rationale": "Cân bằng đạm và năng lượng theo mục tiêu.",
        "cautions": ["Uống đủ nước"],
        "evidenceIds": ["E3"],
        "days": days,
    }))
    .unwrap_or_default()
}

fn generate_plan_json(prompt: &str) -> String {
    let names: Vec<String> = extract_json_array_after(prompt, "DANH SÁCH BÀI TẬP: ")
        .and_then(|v| v.as_array().cloned())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    item.get("name")
                        .and_then(|x| x.as_str())
                        .map(|s| s.to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    let days_per_week = extract_number_after(prompt, "\"daysPerWeek\":").unwrap_or(3.0) as usize;
    let pick = |idx: usize| -> String {
        names
            .get(idx % names.len().max(1))
            .cloned()
            .unwrap_or_else(|| "Bench press".to_string())
    };
    let mut days: Vec<Value> = Vec::new();
    for d in 0..days_per_week.max(1) {
        days.push(json!({
            "name": format!("Buổi {}", d + 1),
            "exercises": [
                { "name": pick(d * 2), "sets": 3, "repMin": 8, "repMax": 12, "targetRir": 2, "restSec": 120 },
                { "name": pick(d * 2 + 1), "sets": 3, "repMin": 8, "repMax": 12, "targetRir": 2, "restSec": 90 },
            ],
        }));
    }
    serde_json::to_string(&json!({
        "name": "Giáo án mẫu",
        "split": "full_body",
        "days": days,
        "rationale": "Volume cân bằng theo bằng chứng.",
        "evidenceIds": ["E1", "E2"],
        "cautions": [],
    }))
    .unwrap_or_default()
}

fn estimate_json(prompt: &str) -> String {
    // Parse cac dong "1. Ten mon — 200 g" trong user content.
    let mut items: Vec<Value> = Vec::new();
    for line in prompt.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.split_once(". ") else {
            continue;
        };
        if rest.0.parse::<usize>().is_err() {
            continue;
        }
        let Some((name, grams_part)) = rest.1.split_once(" — ") else {
            continue;
        };
        let grams: f64 = grams_part
            .trim()
            .trim_end_matches(" g")
            .trim()
            .parse()
            .unwrap_or(100.0);
        items.push(json!({
            "name": name.trim(),
            "calories": (grams * 2.0).round(),
            "proteinG": (grams * 0.1 * 10.0).round() / 10.0,
            "carbsG": (grams * 0.3 * 10.0).round() / 10.0,
            "fatG": (grams * 0.05 * 10.0).round() / 10.0,
            "confidence": "medium",
        }));
    }
    if items.is_empty() {
        items.push(json!({ "name": "Món mẫu", "calories": 200, "proteinG": 10, "carbsG": 30, "fatG": 5, "confidence": "medium" }));
    }
    serde_json::to_string(&json!({
        "items": items,
        "confidence": "medium",
        "assumptions": ["Ước tính theo khối lượng đã nhập"],
        "caveats": ["Có thể lệch do chế biến"],
        "disclaimer": "Đây là ước lượng dinh dưỡng, không phải phép đo chính xác.",
    }))
    .unwrap_or_default()
}

fn dispatch_content(body: &Value) -> String {
    let body_str = serde_json::to_string(body).unwrap_or_default();
    let user_content: String = body
        .get("messages")
        .and_then(|m| m.as_array())
        .and_then(|arr| arr.last())
        .and_then(|last| last.get("content"))
        .map(|c| match c {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        })
        .unwrap_or_default();
    let all = body_str.to_string();
    if all.contains("EXTRACT_FACTS") {
        return serde_json::to_string(&facts_json()).unwrap_or_default();
    }
    if all.contains("WRITE_SUMMARY") {
        return serde_json::to_string(&writer_json()).unwrap_or_default();
    }
    if all.contains("image_url") {
        if all.contains("phân tích ảnh cơ thể") {
            return serde_json::to_string(&json!({
                "overall": "Cơ thể cân đối, vai và ngực phát triển tốt. Tư thế nhìn chung ổn định khi đứng thẳng.",
                "estimatedBodyFat": { "rangeMin": 15, "rangeMax": 20, "confidence": "low", "caveat": "Ước lượng từ ảnh, sai số lớn" },
                "physique": { "summary": "Khung người cân đối", "muscleBalance": ["Ngực và vai cân đối"] },
                "posture": [],
                "goalFit": { "assessment": "Phù hợp mục tiêu duy trì", "gaps": [] },
                "priorities": ["Duy trì volume hiện tại"],
                "trainingAdjustments": [],
                "nutritionAdjustments": [],
                "progressTracking": ["Chụp ảnh đều đặn mỗi tháng"],
                "limitations": ["Ánh sáng hạn chế"],
                "disclaimer": "Chỉ là ước lượng từ ảnh, không thay thế đánh giá y tế.",
            }))
            .unwrap_or_default();
        }
        return serde_json::to_string(&json!({
            "items": [{ "name": "Cơm", "portion": "1 bát", "calories": 400, "proteinG": 10, "carbsG": 60, "fatG": 8, "confidence": "high" }],
            "confidence": "high",
            "assumptions": ["Giả định cơm nấu thường"],
            "caveats": [],
            "disclaimer": "Đây là ước lượng từ ảnh.",
        }))
        .unwrap_or_default();
    }
    if all.contains("ESTIMATE_MEAL") {
        return estimate_json(&user_content);
    }
    if all.contains("MEAL_PLAN_REVIEW") {
        return serde_json::to_string(&json!({
            "headline": "Tuần này khá sát plan",
            "summary": "Bạn bám plan khá tốt trong tuần.",
            "wins": ["Ghi bữa đều"],
            "gaps": [],
            "suggestions": ["Giữ nhịp hiện tại"],
            "caution": "Dựa trên dữ liệu tự ghi.",
        }))
        .unwrap_or_default();
    }
    if all.contains("MEAL_PLAN") {
        return meal_plan_json(&user_content);
    }
    if all.contains("PLAN_ADVISOR") {
        return serde_json::to_string(&json!({
            "rationale": "Bài hỗ trợ tăng tải dần.",
            "noChangeReason": "",
            "changes": [{ "dayName": "Ngày 1", "exerciseName": "Bench press", "field": "sets", "after": 4, "reason": "Tăng nhẹ theo bằng chứng" }],
        }))
        .unwrap_or_default();
    }
    if all.contains("GENERATE_PLAN") {
        if all.contains("INVALID_PLAN_XYZ") {
            return "đây không phải json".to_string();
        }
        return generate_plan_json(&user_content);
    }
    if all.contains("METRICS:") {
        return serde_json::to_string(&json!({
            "headline": "Giáo án khá cân bằng",
            "summary": "Volume phù hợp mục tiêu.",
            "strengths": ["Cân bằng push/pull"],
            "issues": [{ "point": "Một số nhóm cơ hơi ít volume", "severity": "low", "evidenceIds": ["E1"] }],
            "recommendations": [{ "action": "Thêm một buổi cho nhóm còn thiếu", "priority": "medium", "rationale": "Cân bằng volume", "evidenceIds": ["E2"] }],
            "caveats": [],
        }))
        .unwrap_or_default();
    }
    if all.contains("CÁC BẢN TÓM TẮT TOÀN VĂN") {
        return "Tăng tải dần giúp tăng 12% sức mạnh [1], tuy nhiên bằng chứng còn hạn chế vì mẫu nhỏ [1]. Mức độ chắc chắn ở mức vừa.".to_string();
    }
    if all.contains("dịch tài liệu khoa học") {
        return "Đây là bản dịch mẫu của tài liệu khoa học sang tiếng Việt. Nội dung gốc được chuyển ngữ giữ nguyên số liệu và thuật ngữ chuyên môn.".to_string();
    }
    if all.contains("correctIndex") {
        return serde_json::to_string(&quiz_json()).unwrap_or_default();
    }
    "Mình nghĩ cấu trúc này giúp khép và xoay trong cánh tay khi tập luyện, bạn nên áp dụng từ từ và giữ kỹ thuật đúng.".to_string()
}

pub struct FakeAi {
    pub uri: String,
    pub counter: Arc<AtomicUsize>,
}

pub async fn start_fake_ai() -> FakeAi {
    let counter = Arc::new(AtomicUsize::new(0));
    let counter_clone = Arc::clone(&counter);
    let app = Router::new().route(
        "/chat/completions",
        axum::routing::post(move |Json(body): Json<Value>| {
            let counter = Arc::clone(&counter_clone);
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                let is_stream = body.get("stream").and_then(|v| v.as_bool()).unwrap_or(false);
                if is_stream {
                    let sse = "data: {\"choices\":[{\"delta\":{\"content\":\"Trả lời \"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"mẫu từ hệ thống.\"}}],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":5,\"cost\":0.001}}\n\ndata: [DONE]\n\n";
                    return Response::builder()
                        .status(StatusCode::OK)
                        .header("content-type", "text/event-stream")
                        .body(Body::from(sse.to_string()))
                        .expect("build sse response");
                }
                let content = dispatch_content(&body);
                Json(json!({
                    "choices": [{ "message": { "content": content }, "finish_reason": "stop" }],
                    "model": "fake-model",
                    "usage": { "prompt_tokens": 10, "completion_tokens": 5, "cost": 0.001 },
                }))
                .into_response()
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind fake ai");
    let addr = listener.local_addr().expect("fake ai addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("fake ai serve");
    });
    FakeAi {
        uri: format!("http://{addr}"),
        counter,
    }
}

fn oa_result() -> Value {
    json!({
        "title": "Bài báo giả lập OA",
        "authorString": "Nguyễn A, Trần B",
        "pubYear": 2024,
        "journalInfo": { "journal": { "title": "Tạp chí Thể thao" }, "volume": "1", "issue": "2", "yearOfPublication": 2024 },
        "journalTitle": "",
        "pageInfo": "10-20",
        "doi": "10.1000/test.1",
        "pmid": "12345678",
        "pmcid": "PMC9999999",
        "abstractText": "<p>Abstract mẫu về tăng tải dần.</p>",
        "pubTypeList": { "pubType": ["Randomized Controlled Trial"] },
        "isOpenAccess": "Y",
        "citedByCount": 42,
        "fullTextUrlList": { "fullTextUrl": [
            { "url": "https://example.test/pmc", "availability": "Open access", "documentStyle": "HTML" },
            { "url": "https://example.test/paper.pdf", "availability": "Open access", "documentStyle": "PDF" },
        ]},
    })
}

fn paywall_result() -> Value {
    json!({
        "title": "Bài bị paywall",
        "authorString": "Lê C",
        "pubYear": 2023,
        "journalInfo": { "journal": { "title": "Tạp chí Thể thao" }, "volume": "3", "issue": "1", "yearOfPublication": 2023 },
        "pageInfo": "30-40",
        "doi": "10.1000/paywall.1",
        "pmid": "87654321",
        "pmcid": "",
        "abstractText": "<p>Abstract của bài paywall.</p>",
        "pubTypeList": { "pubType": ["Journal Article"] },
        "isOpenAccess": "N",
        "citedByCount": 3,
        "fullTextUrlList": { "fullTextUrl": [] },
    })
}

fn openalex_work() -> Value {
    json!({
        "id": "https://openalex.org/W123",
        "doi": "https://doi.org/10.1000/test.1",
        "title": "Bài báo giả lập OA",
        "display_name": "Bài báo giả lập OA",
        "publication_year": 2024,
        "type": "article",
        "cited_by_count": 42,
        "authorships": [{ "author": { "display_name": "Nguyễn A" } }],
        "abstract_inverted_index": { "Abstract": [0], "mẫu": [1] },
        "ids": { "pmid": "12345678", "pmcid": "PMC9999999" },
        "is_retracted": false,
        "open_access": { "is_oa": true, "oa_status": "gold", "oa_url": "https://example.test/pmc" },
        "primary_location": { "source": { "display_name": "Tạp chí Thể thao", "h_index": 10, "summary_stats": { "2yr_mean_citedness": 2.5 } } },
        "best_oa_location": { "pdf_url": "https://example.test/paper.pdf", "landing_page_url": "https://example.test/pmc", "license": "cc-by" },
        "locations": [
            { "pdf_url": "https://example.test/paper.pdf", "landing_page_url": "https://example.test/pmc", "is_oa": true, "source": { "display_name": "PMC" } }
        ],
        "referenced_works": ["https://openalex.org/W999"],
        "related_works": [],
    })
}

fn openalex_ref_work() -> Value {
    json!({
        "id": "https://openalex.org/W999",
        "doi": "https://doi.org/10.1000/ref.1",
        "title": "Bài tham chiếu",
        "display_name": "Bài tham chiếu",
        "publication_year": 2020,
        "type": "article",
        "cited_by_count": 7,
        "authorships": [{ "author": { "display_name": "Phạm D" } }],
        "abstract_inverted_index": null,
        "ids": {},
        "is_retracted": false,
        "open_access": { "is_oa": false, "oa_status": "closed" },
        "primary_location": { "source": { "display_name": "Tạp chí Khác" } },
        "best_oa_location": null,
        "locations": [],
    })
}

pub async fn start_fake_research() -> String {
    async fn em_search(Query(query): Query<HashMap<String, String>>) -> Json<Value> {
        let q = query.get("query").cloned().unwrap_or_default();
        let results = if q.contains("10.1000/paywall.1") && !q.contains("EXT_ID") {
            vec![paywall_result()]
        } else if q.contains("EXT_ID") {
            vec![oa_result()]
        } else {
            vec![oa_result(), paywall_result()]
        };
        Json(json!({ "resultList": { "result": results } }))
    }
    async fn pmc_xml() -> Response {
        let para = "Nghiên cứu này cho thấy việc tăng tải dần giúp tăng 12% sức mạnh cơ bắp sau tám tuần tập luyện đều đặn. ".repeat(8);
        let xml = format!(
            "<article><body><sec><title>Giới thiệu</title><p>{para}</p></sec><sec><title>Kết quả</title><p>Nhóm tăng tải tăng 12% sức mạnh, p=0,03. In conclusion, tăng tải dần hiệu quả. Limitations: mẫu còn nhỏ.</p></sec></body></article>"
        );
        Response::builder()
            .status(StatusCode::OK)
            .header("content-type", "application/xml")
            .body(Body::from(xml))
            .expect("build xml response")
    }
    async fn crossref_single() -> Json<Value> {
        Json(json!({
            "message": {
                "DOI": "10.1000/test.1",
                "title": ["Bài báo giả lập OA"],
                "author": [{ "given": "Nguyễn", "family": "A" }],
                "container-title": ["Tạp chí Thể thao"],
                "issued": { "date-parts": [[2024]] },
                "volume": "1", "issue": "2", "page": "10-20",
                "type": "journal-article",
                "abstract": "<p>Abstract mẫu.</p>",
                "is-referenced-by-count": 42,
                "URL": "https://doi.org/10.1000/test.1",
            }
        }))
    }
    async fn crossref_search() -> Json<Value> {
        Json(json!({
            "message": { "items": [{
                "DOI": "10.1000/test.1",
                "title": ["Bài báo giả lập OA"],
                "author": [{ "given": "Nguyễn", "family": "A" }],
                "container-title": ["Tạp chí Thể thao"],
                "issued": { "date-parts": [[2024]] },
                "volume": "1", "issue": "2", "page": "10-20",
                "type": "journal-article",
                "abstract": "<p>Abstract mẫu.</p>",
                "is-referenced-by-count": 42,
                "URL": "https://doi.org/10.1000/test.1",
            }] }
        }))
    }
    async fn openalex_work_handler(
        Path(path): Path<String>,
        Query(query): Query<HashMap<String, String>>,
    ) -> Json<Value> {
        if query.contains_key("referenced_works")
            || query
                .get("select")
                .map(|s| s.contains("referenced_works"))
                .unwrap_or(false)
        {
            return Json(json!({ "referenced_works": ["https://openalex.org/W999"] }));
        }
        let _ = path;
        Json(openalex_work())
    }
    async fn openalex_list(Query(query): Query<HashMap<String, String>>) -> Json<Value> {
        let filter = query.get("filter").cloned().unwrap_or_default();
        if filter.contains("openalex_id") {
            return Json(json!({ "results": [openalex_ref_work()] }));
        }
        Json(json!({ "results": [openalex_work()] }))
    }
    async fn unpaywall(Path(path): Path<String>) -> Json<Value> {
        if path.contains("paywall") {
            return Json(json!({
                "is_oa": false,
                "oa_status": "closed",
                "best_oa_location": null,
                "oa_locations": [],
            }));
        }
        Json(json!({
            "is_oa": true,
            "oa_status": "gold",
            "best_oa_location": { "url_for_pdf": "https://example.test/paper.pdf", "url": "https://example.test/pmc", "license": "cc-by" },
            "oa_locations": [],
        }))
    }
    async fn pubmed_esearch() -> Json<Value> {
        Json(json!({ "esearchresult": { "idlist": ["12345678"] } }))
    }
    async fn semantic_scholar() -> Json<Value> {
        Json(json!({ "openAccessPdf": { "url": "https://example.test/paper.pdf" } }))
    }
    let app = Router::new()
        .route("/europepmc/search", get(em_search))
        .route("/europepmc/{pmcid}/fullTextXML", get(pmc_xml))
        .route("/crossref/works", get(crossref_search))
        .route("/crossref/works/{*path}", get(crossref_single))
        .route("/openalex/works", get(openalex_list))
        .route("/openalex/works/{*path}", get(openalex_work_handler))
        .route("/unpaywall/{*path}", get(unpaywall))
        .route("/pubmed/esearch.fcgi", get(pubmed_esearch))
        .route("/s2/paper/{*path}", get(semantic_scholar));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind fake research");
    let addr = listener.local_addr().expect("fake research addr");
    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("fake research serve");
    });
    format!("http://{addr}")
}

pub fn research_env(base: &str) -> Vec<(&'static str, String)> {
    vec![
        ("EUROPEPMC_BASE_URL", format!("{base}/europepmc")),
        ("CROSSREF_BASE_URL", format!("{base}/crossref/works")),
        ("OPENALEX_BASE_URL", format!("{base}/openalex/works")),
        ("UNPAYWALL_BASE_URL", format!("{base}/unpaywall")),
        ("PUBMED_BASE_URL", format!("{base}/pubmed")),
        ("SEMANTICSCHOLAR_BASE_URL", format!("{base}/s2")),
    ]
}
