//! Integration tests for the IronClaw gateway API.
//!
//! These tests run against a live IronClaw instance on localhost:3001.
//! The auth token is read from the GATEWAY_AUTH_TOKEN env var, or
//! defaults to the value printed at agent startup.
//!
//! Start the agent before running: `cargo test --test gateway_integration`

use reqwest::Client;
use serde_json::Value;

const GATEWAY_URL: &str = "http://localhost:3001";

fn auth_token() -> String {
    std::env::var("GATEWAY_AUTH_TOKEN").unwrap_or_else(|_| {
        // Read the token from the running agent's output
        // This is a fallback; set GATEWAY_AUTH_TOKEN for CI
        "test-token".to_string()
    })
}

fn client() -> Client {
    Client::new()
}

fn authed_get(path: &str) -> reqwest::RequestBuilder {
    client()
        .get(format!("{}{}", GATEWAY_URL, path))
        .header("Authorization", format!("Bearer {}", auth_token()))
}

fn authed_post(path: &str) -> reqwest::RequestBuilder {
    client()
        .post(format!("{}{}", GATEWAY_URL, path))
        .header("Authorization", format!("Bearer {}", auth_token()))
        .header("Content-Type", "application/json")
}

// ─── Health ──────────────────────────────────────────────────────

#[tokio::test]
async fn gateway_health_no_auth() {
    let resp = client()
        .get(format!("{}/api/health", GATEWAY_URL))
        .send()
        .await
        .expect("gateway should be reachable");

    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["status"], "healthy");
    assert_eq!(body["channel"], "gateway");
}

// ─── Authentication ──────────────────────────────────────────────

#[tokio::test]
async fn gateway_rejects_no_auth() {
    let resp = client()
        .get(format!("{}/api/chat/threads", GATEWAY_URL))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 401);
}

#[tokio::test]
async fn gateway_rejects_bad_token() {
    let resp = client()
        .get(format!("{}/api/chat/threads", GATEWAY_URL))
        .header("Authorization", "Bearer wrong-token-here")
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 401);
}

// ─── Threads ─────────────────────────────────────────────────────

#[tokio::test]
async fn list_threads() {
    let resp = authed_get("/api/chat/threads").send().await.unwrap();

    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert!(body["threads"].is_array());
}

#[tokio::test]
async fn create_new_thread() {
    let resp = authed_post("/api/chat/thread/new")
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    // Response has "id" field for the new thread
    assert!(
        body["id"].is_string() || body["thread_id"].is_string(),
        "expected thread id in response: {:?}",
        body
    );
}

// ─── Memory ──────────────────────────────────────────────────────

#[tokio::test]
async fn memory_tree() {
    let resp = authed_get("/api/memory/tree").send().await.unwrap();

    // May be 200 or could be empty — either way it should not error
    assert!(resp.status().is_success() || resp.status() == 404);
}

#[tokio::test]
async fn memory_write_and_read() {
    let test_path = format!("test/integration-{}.md", uuid::Uuid::new_v4());
    let content = "# Integration Test\n\nThis is a test document.";

    // Write
    let resp = authed_post("/api/memory/write")
        .json(&serde_json::json!({
            "path": test_path,
            "content": content
        }))
        .send()
        .await
        .unwrap();

    assert!(resp.status().is_success(), "write failed: {}", resp.status());

    // Read back
    let resp = authed_get(&format!("/api/memory/read?path={}", test_path))
        .send()
        .await
        .unwrap();

    assert!(resp.status().is_success(), "read failed: {}", resp.status());
    let body: Value = resp.json().await.unwrap();
    assert!(
        body["content"]
            .as_str()
            .unwrap_or("")
            .contains("Integration Test"),
        "content should contain what we wrote"
    );
}

#[tokio::test]
async fn memory_search() {
    let resp = authed_post("/api/memory/search")
        .json(&serde_json::json!({
            "query": "integration test",
            "limit": 5
        }))
        .send()
        .await
        .unwrap();

    // Search may return empty results, but should not error
    assert!(resp.status().is_success(), "search failed: {}", resp.status());
}

// ─── Jobs ────────────────────────────────────────────────────────

#[tokio::test]
async fn list_jobs() {
    let resp = authed_get("/api/jobs").send().await.unwrap();

    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert!(body["jobs"].is_array());
}

#[tokio::test]
async fn job_summary() {
    let resp = authed_get("/api/jobs/summary").send().await.unwrap();

    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    // Summary should have total count
    assert!(body["total"].is_number());
}

// ─── Gateway Status ──────────────────────────────────────────────

#[tokio::test]
async fn gateway_status() {
    let resp = authed_get("/api/gateway/status").send().await.unwrap();

    assert_eq!(resp.status(), 200);
}

// ─── Chat Send ───────────────────────────────────────────────────

#[tokio::test]
async fn send_chat_message() {
    // Create a thread first
    let resp = authed_post("/api/chat/thread/new")
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let thread_id = body["id"]
        .as_str()
        .or_else(|| body["thread_id"].as_str())
        .unwrap_or("default");

    // Send a message
    let resp = authed_post("/api/chat/send")
        .json(&serde_json::json!({
            "content": "hello, this is a test message",
            "thread_id": thread_id
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status(), 202);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["status"], "accepted");
}

// ─── Extensions ──────────────────────────────────────────────────

#[tokio::test]
async fn list_extensions() {
    let resp = authed_get("/api/extensions").send().await.unwrap();

    // 200 with list, 404 if not found, 501 if secrets store not configured
    let status = resp.status().as_u16();
    assert!(
        status == 200 || status == 404 || status == 500 || status == 501,
        "unexpected status: {}",
        status
    );
}
