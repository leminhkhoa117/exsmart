use std::{
    collections::HashMap,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    body::Body,
    http::{HeaderMap, Request, StatusCode},
    Router,
};
use mongodb::Database;
use pt_brain_server::{
    app::{build_app, AppState},
    config::Config,
    db,
};
use serde_json::{json, Value};
use tower::ServiceExt;
use wiremock::{
    matchers::{method, path},
    Mock, MockServer, ResponseTemplate,
};

fn unique_email(prefix: &str) -> String {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{prefix}-{ms}@example.com")
}

async fn setup() -> (Router, Database) {
    let uri = std::env::var("TEST_MONGO_URI")
        .unwrap_or_else(|_| "mongodb://127.0.0.1:27018/pt-brain-test?replicaSet=rs0".to_string());
    let database = db::connect(&uri)
        .await
        .unwrap_or_else(|e| panic!("khong ket noi duoc Mongo test ({uri}): {e}"));
    db::ensure_indexes(&database).await.expect("ensure indexes");
    let _ = db::apply_validators(&database).await;
    let mut env = HashMap::new();
    env.insert("NODE_ENV".to_string(), "test".to_string());
    env.insert(
        "JWT_ACCESS_SECRET".to_string(),
        "test-access-secret-0123456789".to_string(),
    );
    env.insert(
        "JWT_REFRESH_SECRET".to_string(),
        "test-refresh-secret-0123456789".to_string(),
    );
    if let Ok(off_base) = std::env::var("TEST_OFF_BASE_URL") {
        env.insert("OPENFOODFACTS_BASE_URL".to_string(), off_base);
    }
    let cfg = Config::from_map(&env).expect("config test hop le");
    let app = build_app(AppState::new(Arc::new(cfg), Some(database.clone())));
    (app, database)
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

async fn call(
    app: &Router,
    method: &str,
    path: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, HeaderMap, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("x-requested-with", "XMLHttpRequest");
    if let Some(c) = cookie {
        builder = builder.header("cookie", c);
    }
    let body_bytes = match &body {
        Some(v) => {
            builder = builder.header("content-type", "application/json");
            Body::from(serde_json::to_vec(v).unwrap())
        }
        None => Body::empty(),
    };
    let req = builder.body(body_bytes).expect("build request");
    let res = app.clone().oneshot(req).await.expect("oneshot");
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("read body");
    let value: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, headers, value)
}

async fn register(app: &Router, email: &str) -> String {
    let (status, headers, body) = call(app, "POST", "/api/auth/register", None,
        Some(json!({ "email": email, "password": "StrongPass987", "name": "Lan Anh", "remember": true }))).await;
    assert_eq!(status, StatusCode::CREATED, "register: {body}");
    cookies_from(&headers)
}

fn cycle_days_json() -> Value {
    let day = json!({
        "label": "Ngày mẫu",
        "meals": [{ "type": "breakfast", "name": "", "foods": [{ "name": "Yến mạch", "portion": "50 g", "calories": 500, "proteinG": 30, "carbsG": 60, "fatG": 15 }] }]
    });
    Value::Array(vec![day; 7])
}

#[tokio::test]
async fn meals_flow() {
    let (app, _db) = setup().await;
    let cookie = register(&app, &unique_email("meals")).await;

    let (status, _, body) = call(&app, "POST", "/api/meals/manual", Some(&cookie), Some(json!({
        "dateKey": "2026-12-01", "mealType": "lunch",
        "items": [
            { "name": "Cơm gà", "portion": "1 bát", "calories": 650, "proteinG": 35, "carbsG": 70, "fatG": 20 },
            { "name": "Rau luộc", "calories": 50, "proteinG": 2, "carbsG": 8, "fatG": 1 }
        ]
    }))).await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    assert_eq!(
        body["data"]["meal"]["analysis"]["totals"]["calories"].as_f64(),
        Some(700.0)
    );
    assert_eq!(
        body["data"]["meal"]["analysis"]["totals"]["proteinG"].as_f64(),
        Some(37.0)
    );
    let meal_id = body["data"]["meal"]["_id"].as_str().unwrap().to_string();

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/meals/manual",
        Some(&cookie),
        Some(json!({
            "dateKey": "2026-12-01", "mealType": "breakfast", "source": "barcode",
            "items": [{ "name": "Sữa", "calories": 200, "proteinG": 8, "carbsG": 12, "fatG": 8 }]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    assert_eq!(body["data"]["meal"]["analysis"]["confidence"], "high");
    assert!(body["data"]["meal"]["analysis"]["assumptions"][0]
        .as_str()
        .unwrap()
        .contains("mã vạch"));

    let (status, _, body) = call(
        &app,
        "GET",
        "/api/meals?date=2026-12-01",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["meals"].as_array().unwrap().len(), 2);

    let (status, _, body) = call(
        &app,
        "GET",
        "/api/meals/summary?date=2026-12-01",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["meals"], 2);
    assert_eq!(body["data"]["totals"]["calories"].as_f64(), Some(900.0));

    let (status, _, body) = call(&app, "PATCH", &format!("/api/meals/{meal_id}"), Some(&cookie),
        Some(json!({ "items": [{ "name": "Cơm gà", "calories": 600, "proteinG": 30, "carbsG": 60, "fatG": 18 }] }))).await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(
        body["data"]["meal"]["analysis"]["totals"]["calories"].as_f64(),
        Some(600.0)
    );
    assert_eq!(body["data"]["meal"]["source"], "manual");

    let (status, _, _) = call(
        &app,
        "GET",
        "/api/meals?date=2026-13-40",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // S6: estimate goi AI that; test env chua cau hinh AI_API_KEY -> 503
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/meals/estimate",
        Some(&cookie),
        Some(json!({ "mealType": "lunch", "items": [{ "name": "Phở", "grams": 400 }] })),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "body={body}");

    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/meals/{meal_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_status, _, body) = call(
        &app,
        "GET",
        "/api/meals?date=2026-12-01",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(body["data"]["meals"].as_array().unwrap().len(), 1);

    // IDOR: user khac khong sua duoc bua cua nguoi nay
    let cookie2 = register(&app, &unique_email("meals-other")).await;
    let (status, _, _) = call(
        &app,
        "PATCH",
        &format!("/api/meals/{meal_id}"),
        Some(&cookie2),
        Some(json!({ "notes": "hack" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn meal_plans_flow() {
    let (app, _db) = setup().await;
    let cookie = register(&app, &unique_email("plans")).await;

    // Ho so + can nang de tinh targets cho plan nguon ai
    let (status, _, _) = call(&app, "PATCH", "/api/me", Some(&cookie),
        Some(json!({ "profile": { "sex": "male", "heightCm": 175, "birthDate": "1996-06-01", "activityLevel": "moderate", "weightKg": 70 } }))).await;
    assert_eq!(status, StatusCode::OK);

    // Ngày tương đối theo hôm nay (VN): ngày cố định 2026-12-01..14 đã hết
    // hạn khi chạy sau 14/12/2026 khiến bước activate bị từ chối (400).
    let plan_start =
        (chrono::Utc::now() + chrono::Duration::hours(7)).date_naive() - chrono::Duration::days(13);
    let plan_end = plan_start + chrono::Duration::days(13);
    let start_date = plan_start.format("%Y-%m-%d").to_string();
    let end_date = plan_end.format("%Y-%m-%d").to_string();
    let week2_date = (plan_start + chrono::Duration::days(7))
        .format("%Y-%m-%d")
        .to_string();
    let meal_date = (plan_start + chrono::Duration::days(1))
        .format("%Y-%m-%d")
        .to_string();
    let future_start = (plan_end + chrono::Duration::days(30))
        .format("%Y-%m-%d")
        .to_string();
    let future_end = (plan_end + chrono::Duration::days(36))
        .format("%Y-%m-%d")
        .to_string();
    let create_payload = |name: &str, source: &str| {
        json!({
            "name": name, "goal": "maintain", "startDate": start_date.as_str(), "endDate": end_date.as_str(),
            "source": source, "cycleDays": cycle_days_json()
        })
    };

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/meal-plans",
        Some(&cookie),
        Some(create_payload("Plan tay", "manual")),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    assert_eq!(
        body["data"]["plan"]["dailyTargets"]["calories"].as_f64(),
        Some(500.0)
    );
    assert_eq!(body["data"]["plan"]["status"], "active");
    let plan_id = body["data"]["plan"]["_id"].as_str().unwrap().to_string();

    // Plan thu hai (nguon ai, can ho so + can nang trong BodyLog) -> targets tinh bang code; plan cu bi archived
    let (status, _, _) = call(
        &app,
        "PUT",
        "/api/metrics/2026-12-01",
        Some(&cookie),
        Some(json!({ "weightKg": 70 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/meal-plans",
        Some(&cookie),
        Some(create_payload("Plan AI", "ai")),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    // BMR nam 70kg/175cm/30t = 1649 -> TDEE moderate = 2556 -> maintain calories = 2556
    assert_eq!(
        body["data"]["plan"]["dailyTargets"]["calories"].as_f64(),
        Some(2556.0),
        "body={body}"
    );
    let ai_plan_id = body["data"]["plan"]["_id"].as_str().unwrap().to_string();

    let (status, _, body) = call(&app, "GET", "/api/meal-plans", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    let plans = body["data"]["plans"].as_array().unwrap();
    let first = plans
        .iter()
        .find(|p| p["_id"] == plan_id)
        .expect("plan dau");
    assert_eq!(first["status"], "archived");

    // Sua plan nguon ai -> 400; kich hoat lai plan thu cong -> active
    let (status, _, body) = call(
        &app,
        "PUT",
        &format!("/api/meal-plans/{ai_plan_id}"),
        Some(&cookie),
        Some(create_payload("Plan AI sua", "ai")),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");
    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/meal-plans/{plan_id}/activate"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["plan"]["status"], "active");

    // Ghi bua khop plan ngay 2026-12-02 de tinh adherence tuan dau
    let (status, _, _) = call(&app, "POST", "/api/meals/manual", Some(&cookie), Some(json!({
        "dateKey": meal_date.as_str(), "mealType": "breakfast",
        "items": [{ "name": "Yến mạch", "calories": 500, "proteinG": 30, "carbsG": 60, "fatG": 15 }]
    }))).await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, _, body) = call(
        &app,
        "GET",
        &format!("/api/meal-plans/{plan_id}/adherence?weekStart={start_date}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["adherence"]["countedDays"], 7, "body={body}");
    assert_eq!(body["data"]["adherence"]["loggedDays"], 1);
    assert_eq!(body["data"]["adherence"]["score"], 66);
    assert_eq!(body["data"]["adherence"]["grade"], "Trung bình");

    let (status, _, _) = call(
        &app,
        "GET",
        &format!("/api/meal-plans/{plan_id}/adherence?weekStart={week2_date}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _, body) = call(
        &app,
        "GET",
        &format!("/api/meal-plans/{plan_id}/reviews"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["weeks"].as_array().unwrap().len(), 2);
    assert_eq!(body["data"]["weeks"][0]["hasReview"], false);

    let (status, _, _) = call(
        &app,
        "POST",
        &format!("/api/meal-plans/{plan_id}/reviews"),
        Some(&cookie),
        Some(json!({ "weekStart": start_date.as_str() })),
    )
    .await;
    // S6: chua cau hinh AI key -> review dung fallback theo quy tac, van luu 201
    assert_eq!(status, StatusCode::CREATED);

    let (status, _, _) = call(
        &app,
        "POST",
        "/api/meal-plans/suggest-ai",
        Some(&cookie),
        Some(json!({ "startDate": "2020-01-01", "endDate": "2020-01-07" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _, _) = call(
        &app,
        "POST",
        "/api/meal-plans/suggest-ai",
        Some(&cookie),
        Some(json!({ "startDate": future_start.as_str(), "endDate": future_end.as_str() })),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);

    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/meal-plans/{plan_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = call(
        &app,
        "GET",
        &format!("/api/meal-plans/{plan_id}/adherence"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn foods_flow_with_fake_upstream() {
    // Fake Open Food Facts loopback
    let server = MockServer::start().await;
    let gtin = "3017620422003";
    Mock::given(method("GET"))
        .and(path(format!("/api/v3/product/{gtin}.json")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": 1,
            "product": {
                "product_name": "Nutella", "brands": "Ferrero, Nutella", "quantity": "400 g e",
                "image_front_url": "https://example.test/nutella.jpg",
                "nutriments": { "energy-kcal_100g": 539, "proteins_100g": 6.3, "carbohydrates_100g": 57.5, "fat_100g": 30.9 }
            }
        })))
        .mount(&server)
        .await;
    std::env::set_var("TEST_OFF_BASE_URL", server.uri());

    let (app, database) = setup().await;
    let cookie = register(&app, &unique_email("foods")).await;
    // Xoa cache barcode con sot tu lan chay truoc de dem request upstream chinh xac.
    database
        .collection::<bson::Document>("foodcaches")
        .delete_one(bson::doc! { "gtin": "3017620422003" })
        .await
        .expect("clear food cache");

    // Sai check digit -> 400
    let (status, _, body) = call(
        &app,
        "GET",
        "/api/foods/barcode/3017620422004",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("số kiểm tra"));

    // Tim thay qua fake upstream
    let (status, _, body) = call(
        &app,
        "GET",
        &format!("/api/foods/barcode/{gtin}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["found"], true);
    assert_eq!(body["data"]["name"], "Nutella");
    assert_eq!(body["data"]["quantityGrams"].as_f64(), Some(400.0));
    assert_eq!(body["data"]["per100g"]["kcal"].as_f64(), Some(539.0));

    // Lan hai tu cache, khong goi upstream nua
    let (status, _, _) = call(
        &app,
        "GET",
        &format!("/api/foods/barcode/{gtin}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let requests = server.received_requests().await.expect("received requests");
    assert_eq!(requests.len(), 1, "cache phai chan lan goi thu hai");

    // Ma hop le nhung khong co trong fake upstream (404) -> found:false
    let (status, _, body) = call(
        &app,
        "GET",
        "/api/foods/barcode/049000050103",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["found"], false);

    // Favorites: tao, cap nhat theo (ten+khau phan), bua mau tu tinh tong, use, xoa
    let (status, _, body) = call(&app, "POST", "/api/foods/favorites", Some(&cookie),
        Some(json!({ "name": "Cơm gà", "portion": "1 bát", "calories": 650, "proteinG": 35, "source": "manual" }))).await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    let fav_id = body["data"]["favorite"]["_id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, _, body) = call(&app, "POST", "/api/foods/favorites", Some(&cookie),
        Some(json!({ "name": "Cơm gà", "portion": "1 bát", "calories": 700, "proteinG": 38, "source": "manual" }))).await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["favorite"]["_id"], fav_id);
    assert_eq!(body["data"]["favorite"]["calories"].as_f64(), Some(700.0));

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/foods/favorites",
        Some(&cookie),
        Some(json!({
            "name": "Bữa combo", "kind": "meal", "calories": 9999,
            "items": [
                { "name": "A", "calories": 100, "proteinG": 10, "carbsG": 5, "fatG": 2 },
                { "name": "B", "calories": 200, "proteinG": 20, "carbsG": 10, "fatG": 4 }
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    assert_eq!(body["data"]["favorite"]["calories"].as_f64(), Some(300.0));
    assert_eq!(body["data"]["favorite"]["proteinG"].as_f64(), Some(30.0));
    let combo_id = body["data"]["favorite"]["_id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/foods/favorites/{combo_id}/use"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["favorite"]["useCount"], 1);

    let (status, _, body) = call(&app, "GET", "/api/foods/favorites", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["favorites"].as_array().unwrap().len(), 2);
    assert_eq!(body["data"]["favorites"][0]["name"], "Bữa combo");

    let cookie2 = register(&app, &unique_email("foods-other")).await;
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/foods/favorites/{combo_id}"),
        Some(&cookie2),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/foods/favorites/{combo_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/foods/favorites/{combo_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
