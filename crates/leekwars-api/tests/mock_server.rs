//! Client behaviour against a local mock server.

use std::time::Duration;

use leekwars_api::{ApiError, CachePolicy, Client, Token};
use serde_json::{Value, json};
use wiremock::matchers::{body_string, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn temp_dir(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("leekwars-api-{name}-{}", std::process::id()))
}

async fn client(server: &MockServer) -> leekwars_api::ClientBuilder {
    Client::builder()
        .base_url(format!("{}/api", server.uri()))
        .min_interval(Duration::ZERO)
}

#[tokio::test]
async fn prefer_uses_the_cache() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/thing/get/1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"n": 1})))
        .expect(2)
        .mount(&server)
        .await;
    let client = client(&server)
        .await
        .cache_dir(temp_dir("prefer"))
        .build()
        .unwrap();
    for _ in 0..3 {
        let v: Value = client
            .get("thing/get/1", CachePolicy::Prefer)
            .await
            .unwrap();
        assert_eq!(v, json!({"n": 1}));
    }
    // Refresh fetches again (second and last expected request), Bypass would too.
    let _: Value = client
        .get("thing/get/1", CachePolicy::Refresh)
        .await
        .unwrap();
    let _: Value = client
        .get("thing/get/1", CachePolicy::MaxAge(Duration::from_secs(60)))
        .await
        .unwrap();
}

#[tokio::test]
async fn sends_the_token_as_bearer() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/farmer/get-from-token"))
        .and(header("authorization", "Bearer abc123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"farmer": {"id": 7}})))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server)
        .await
        .token(Token::new("abc123"))
        .build()
        .unwrap();
    assert!(client.is_authenticated());
    assert_eq!(client.whoami().await.unwrap()["farmer"]["id"], 7);
}

#[tokio::test]
async fn posts_forms() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/garden/start-solo-fight"))
        .and(body_string("leek_id=1&target_id=2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"fight": 99})))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server).await.build().unwrap();
    let v: Value = client
        .post_form(
            "garden/start-solo-fight",
            &[("leek_id", "1"), ("target_id", "2")],
        )
        .await
        .unwrap();
    assert_eq!(v["fight"], 99);
}

#[tokio::test]
async fn maps_errors() {
    let server = MockServer::start().await;
    Mock::given(path("/api/a"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"error": "wrong_token"})))
        .mount(&server)
        .await;
    Mock::given(path("/api/b"))
        .respond_with(ResponseTemplate::new(500).set_body_string("oops"))
        .mount(&server)
        .await;
    Mock::given(path("/api/c"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"error": "not_found"})))
        .mount(&server)
        .await;
    Mock::given(path("/api/d"))
        .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
        .mount(&server)
        .await;
    let client = client(&server)
        .await
        .token(Token::new("secret-token"))
        .build()
        .unwrap();
    let err = client
        .get::<Value>("a", CachePolicy::Bypass)
        .await
        .unwrap_err();
    assert!(matches!(&err, ApiError::Api { status: 401, error, .. } if error == "wrong_token"));
    assert!(!err.to_string().contains("secret-token"));
    let err = client
        .get::<Value>("b", CachePolicy::Bypass)
        .await
        .unwrap_err();
    assert!(matches!(&err, ApiError::Http { status: 500, body, .. } if body == "oops"));
    let err = client
        .get::<Value>("c", CachePolicy::Bypass)
        .await
        .unwrap_err();
    assert!(matches!(&err, ApiError::Api { status: 200, .. }));
    let err = client
        .get::<Value>("d", CachePolicy::Bypass)
        .await
        .unwrap_err();
    assert!(matches!(&err, ApiError::Json { .. }));
}

#[tokio::test]
async fn typed_fight() {
    let server = MockServer::start().await;
    let record = include_str!("../../leekwars-fightlog/tests/fixtures/solo.json");
    Mock::given(path("/api/fight/get/1"))
        .respond_with(ResponseTemplate::new(200).set_body_string(record))
        .mount(&server)
        .await;
    let client = client(&server).await.build().unwrap();
    let fight = client.fight(1, CachePolicy::Bypass).await.unwrap();
    assert_eq!(fight.body, record.as_bytes());
    assert!(!fight.record.data.actions.is_empty());
}

#[tokio::test]
async fn spaces_requests() {
    let server = MockServer::start().await;
    Mock::given(path("/api/x"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!(1)))
        .mount(&server)
        .await;
    let client = Client::builder()
        .base_url(format!("{}/api/", server.uri()))
        .min_interval(Duration::from_millis(50))
        .build()
        .unwrap();
    let clone = client.clone();
    let start = std::time::Instant::now();
    let (a, b, c) = tokio::join!(
        client.get::<Value>("x", CachePolicy::Bypass),
        clone.get::<Value>("x", CachePolicy::Bypass),
        client.get::<Value>("x", CachePolicy::Bypass),
    );
    a.unwrap();
    b.unwrap();
    c.unwrap();
    assert!(start.elapsed() >= Duration::from_millis(100));
}
