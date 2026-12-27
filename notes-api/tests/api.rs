//! Test của API, chạy qua `Router` mà không mở cổng mạng.
//!
//! Cách làm: `router(...)` cho ra một `Router` mà cũng là một "dịch vụ" của Tower: nhận
//! `Request`, trả `Response`. `app.clone().oneshot(request)` gọi nó đúng một lần (`oneshot` đến
//! từ `tower::ServiceExt`). Nhanh, không cần cổng, không cần `curl`. Framework test như vậy ở
//! mọi unit test của `fw-http`; test e2e thì dùng server thật.
//!
//! `Router` là `Clone` (rẻ): mỗi lần gọi `oneshot` cần một bản riêng, nên có `app.clone()`.
//! Mọi bản clone dùng chung cùng `AppState`, tức cùng "database".

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use notes_api::{AppState, router};
use serde_json::{Value, json};
use tower::ServiceExt;

fn app() -> Router {
    router(AppState::new())
}

/// Gửi một request, trả `(status, body)`. Body rỗng → `Value::Null`; body không phải JSON → `Value::String`.
async fn call(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(json) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    let response = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    (status, value)
}

async fn create(app: &Router, title: &str) -> Value {
    let (status, note) = call(app, "POST", "/v1/notes", Some(json!({"title": title}))).await;
    assert_eq!(status, StatusCode::CREATED);
    note
}

// 1 ---------------------------------------------------------------------------------------

#[tokio::test]
async fn health_is_ok() {
    let (status, body) = call(&app(), "GET", "/health", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"status": "ok"}));
}

// 2 ---------------------------------------------------------------------------------------

#[tokio::test]
async fn create_returns_201_and_the_note() {
    let app = app();
    let (status, note) = call(
        &app,
        "POST",
        "/v1/notes",
        Some(json!({"title": "Đi chợ", "body": "sữa, trứng"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        note,
        json!({"id": 1, "title": "Đi chợ", "body": "sữa, trứng"})
    );
    let (_, second) = call(
        &app,
        "POST",
        "/v1/notes",
        Some(json!({"title": "b", "body": ""})),
    )
    .await;
    assert_eq!(second["id"], 2);
}

#[tokio::test]
async fn create_trims_the_title() {
    let note = create(&app(), "  Đi chợ  ").await;
    assert_eq!(note["title"], "Đi chợ");
}

#[tokio::test]
async fn create_without_a_body_uses_an_empty_one() {
    let (status, note) = call(&app(), "POST", "/v1/notes", Some(json!({"title": "x"}))).await;
    assert_eq!(status, StatusCode::CREATED, "{note}");
    assert_eq!(note["body"], "");
}

#[tokio::test]
async fn create_rejects_a_blank_title() {
    let app = app();
    for title in ["", "   "] {
        let (status, _) = call(&app, "POST", "/v1/notes", Some(json!({"title": title}))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "title {title:?}");
    }
    // Không có note nào được tạo.
    let (_, list) = call(&app, "GET", "/v1/notes", None).await;
    assert_eq!(list, json!([]));
}

// 3 ---------------------------------------------------------------------------------------

#[tokio::test]
async fn list_returns_notes_in_id_order() {
    let app = app();
    let (status, list) = call(&app, "GET", "/v1/notes", None).await;
    assert_eq!((status, list), (StatusCode::OK, json!([])));
    create(&app, "b").await;
    create(&app, "a").await;
    let (_, list) = call(&app, "GET", "/v1/notes", None).await;
    let titles: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["b", "a"]);
}

// 4 ---------------------------------------------------------------------------------------

#[tokio::test]
async fn get_one_returns_the_note() {
    let app = app();
    create(&app, "một").await;
    create(&app, "hai").await;
    let (status, note) = call(&app, "GET", "/v1/notes/2", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(note["title"], "hai");
}

#[tokio::test]
async fn get_one_of_a_missing_note_is_404() {
    let (status, _) = call(&app(), "GET", "/v1/notes/99", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_path_that_is_not_a_number_is_400() {
    // Axum tự từ chối: `Path<u64>` không đổi được "abc" thành số. Bạn không viết dòng nào cho việc này.
    let (status, body) = call(&app(), "GET", "/v1/notes/abc", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    // Body là chữ thường, không phải JSON. Ngày 17 đổi mọi lỗi thành một dạng JSON thống nhất.
    assert!(body.is_string(), "{body}");
}

// 5 ---------------------------------------------------------------------------------------

#[tokio::test]
async fn update_changes_only_the_given_fields() {
    let app = app();
    call(
        &app,
        "POST",
        "/v1/notes",
        Some(json!({"title": "cũ", "body": "giữ nguyên"})),
    )
    .await;
    let (status, note) = call(
        &app,
        "PATCH",
        "/v1/notes/1",
        Some(json!({"title": "  mới  "})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(note, json!({"id": 1, "title": "mới", "body": "giữ nguyên"}));
    let (_, note) = call(&app, "PATCH", "/v1/notes/1", Some(json!({"body": "đổi"}))).await;
    assert_eq!(note, json!({"id": 1, "title": "mới", "body": "đổi"}));
    // PATCH rỗng: không đổi gì, vẫn 200.
    let (status, same) = call(&app, "PATCH", "/v1/notes/1", Some(json!({}))).await;
    assert_eq!((status, same), (StatusCode::OK, note));
}

#[tokio::test]
async fn update_of_a_missing_note_is_404() {
    let (status, _) = call(&app(), "PATCH", "/v1/notes/7", Some(json!({"title": "x"}))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn update_rejects_a_blank_title() {
    let app = app();
    create(&app, "giữ").await;
    let (status, _) = call(&app, "PATCH", "/v1/notes/1", Some(json!({"title": "  "}))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (_, note) = call(&app, "GET", "/v1/notes/1", None).await;
    assert_eq!(note["title"], "giữ", "title không được đổi khi bị từ chối");
    // Title kiểm tra trước, note tìm sau: note không tồn tại mà title rỗng thì 400, không phải 404.
    let (status, _) = call(&app, "PATCH", "/v1/notes/99", Some(json!({"title": ""}))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

// 6 ---------------------------------------------------------------------------------------

#[tokio::test]
async fn remove_returns_204_then_404() {
    let app = app();
    create(&app, "x").await;
    let (status, body) = call(&app, "DELETE", "/v1/notes/1", None).await;
    assert_eq!((status, body), (StatusCode::NO_CONTENT, Value::Null));
    let (status, _) = call(&app, "GET", "/v1/notes/1", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(&app, "DELETE", "/v1/notes/1", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

// Hành vi mặc định của axum (không cần handler nào) ---------------------------------------

#[tokio::test]
async fn axum_answers_404_for_unknown_routes_and_405_for_wrong_methods() {
    let app = app();
    let (status, _) = call(&app, "GET", "/v1/khong-co", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(&app, "PUT", "/v1/notes", Some(json!({}))).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn axum_rejects_bad_json_before_the_handler_runs() {
    let app = app();
    // JSON hỏng → 400.
    let request = Request::builder()
        .method("POST")
        .uri("/v1/notes")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{không phải json"))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    // Thiếu header content-type → 415.
    let request = Request::builder()
        .method("POST")
        .uri("/v1/notes")
        .body(Body::from(r#"{"title":"x"}"#))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    // JSON đúng cú pháp nhưng sai kiểu (title là số) → 422.
    let (status, _) = call(&app, "POST", "/v1/notes", Some(json!({"title": 5}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

// Đồng thời --------------------------------------------------------------------------------

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_creates_get_distinct_ids() {
    let app = app();
    let mut tasks = Vec::new();
    for i in 0..50 {
        let app = app.clone();
        tasks.push(tokio::spawn(async move {
            let (status, note) = call(
                &app,
                "POST",
                "/v1/notes",
                Some(json!({"title": format!("n{i}")})),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED);
            note["id"].as_u64().unwrap()
        }));
    }
    let mut ids = Vec::new();
    for task in tasks {
        ids.push(task.await.unwrap());
    }
    ids.sort();
    assert_eq!(ids, (1..=50).collect::<Vec<u64>>());
    let (_, list) = call(&app, "GET", "/v1/notes", None).await;
    assert_eq!(list.as_array().unwrap().len(), 50);
}
