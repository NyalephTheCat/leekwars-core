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

#[tokio::test]
async fn typed_farmer_keeps_every_inventory_list() {
    let server = MockServer::start().await;
    let farmer = json!({"farmer": {
        "id": 7, "name": "f", "habs": 100, "crystals": 3, "login": "x",
        "leeks": {"11": {"id": 11, "name": "a", "level": 301, "capital": 0, "talent": 5,
                         "ai_path": "x/a.ls", "life": 3000}},
        "weapons": [{"id": 1, "template": 37, "quantity": 2, "time": 0}],
        "potions": [{"id": 2, "template": 58, "quantity": 1}, {"id": 3, "template": 49, "quantity": 4}],
        "alterations": [{"id": 4, "template": 533, "quantity": 5}],
        "components": [{"id": 5, "template": 307, "quantity": 1, "stats": {"wisdom": 4}}],
        "ai_tree": {"files": [{"path": "x/a.ls", "mtime": 1, "valid": true, "version": 4}],
                    "folders": ["x"], "bin": [], "leek_ais": {"11": "x/a.ls"}},
        "fight_history": [{"id": 99, "status": 2, "date": 1, "type": 0, "context": 3}]
    }});
    Mock::given(path("/api/farmer/get-from-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(farmer))
        .mount(&server)
        .await;
    let client = client(&server).await.build().unwrap();
    let f = client.farmer().await.unwrap();
    assert_eq!((f.id, f.habs, f.crystals), (7, 100, 3));
    assert_eq!(f.leeks["11"].ai_path.as_deref(), Some("x/a.ls"));
    let lists: Vec<_> = f.inventory().map(|(l, i)| (l, i.template)).collect();
    assert!(lists.contains(&("potions", 58)));
    assert!(lists.contains(&("alterations", 533)));
    assert_eq!(f.components[0].other["stats"]["wisdom"], 4);
    assert_eq!(f.ai_tree.unwrap().leek_ais["11"], "x/a.ls");
    assert!(f.fight_history[0].is_finished());
    assert_eq!(f.other["login"], "x");
}

#[tokio::test]
async fn typed_leek_history_tree_and_reads() {
    let server = MockServer::start().await;
    Mock::given(path("/api/leek/get-private/11"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 11, "name": "a", "level": 301, "capital": 0, "life": 2030, "total_life": 2706,
            "weapons": [{"id": 9, "template": 43}], "chips": [],
            "components": [{"id": 8, "template": 307, "stats": null}, null],
            "ai": {"path": "x/a.ls"}, "fights": []
        })))
        .mount(&server)
        .await;
    Mock::given(path("/api/history/get-leek-history/11"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "entity": {}, "fights": [{"id": 5, "status": 2}, {"id": 6, "status": 1}]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/ai/read-many"))
        .and(body_string("paths=%5B%22x%2Fa.ls%22%5D"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "files": [{"path": "x/a.ls", "code": "return 1;"}], "skipped": [], "remaining": []
        })))
        .mount(&server)
        .await;
    Mock::given(path("/api/market/get-item-templates"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"items": {
            "0": {"id": 49, "type": 3, "name": "potion_restat", "price": 500000, "buyable": true}
        }})))
        .mount(&server)
        .await;
    let client = client(&server).await.build().unwrap();
    let leek = client.leek_private(11, CachePolicy::Bypass).await.unwrap();
    assert_eq!(leek.total(leekwars_data::Stat::Life), Some(2706));
    assert_eq!(leek.stat(leekwars_data::Stat::Life), Some(2030));
    assert_eq!(leek.ai_path(), Some("x/a.ls"));
    assert_eq!(leek.components.len(), 2);
    assert!(leek.components[1].is_none());
    assert_eq!(leek.to_value()["total_life"], 2706);
    let fights = client.leek_history(11, CachePolicy::Bypass).await.unwrap();
    assert_eq!(fights.iter().filter(|f| f.is_finished()).count(), 1);
    let read = client.ai_read_many(&["x/a.ls"]).await.unwrap();
    assert_eq!(read.files[0].code, "return 1;");
    let market = client.market_items(CachePolicy::Bypass).await.unwrap();
    assert_eq!(market[0].price, Some(500000));
}

#[tokio::test]
async fn sends_put_and_delete_forms() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/leek/remove-weapon"))
        .and(body_string("weapon_id=3"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/leek/set-gender"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server).await.build().unwrap();
    let _: Value = client
        .send_form(
            leekwars_api::Method::Delete,
            "leek/remove-weapon",
            &[("weapon_id", "3")],
        )
        .await
        .unwrap();
    let _: Value = client
        .send_form(
            leekwars_api::Method::Put,
            "leek/set-gender",
            &[("gender", "1")],
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn retries_after_rate_limit() {
    let server = MockServer::start().await;
    Mock::given(path("/api/x"))
        .respond_with(
            ResponseTemplate::new(429)
                .set_body_json(json!({"error": "rate_limit", "limit": 5, "retry_after": 0})),
        )
        .up_to_n_times(2)
        .mount(&server)
        .await;
    Mock::given(path("/api/x"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
        .mount(&server)
        .await;
    let client = client(&server).await.build().unwrap();
    let v: Value = client.post_form("x", &[("a", "1")]).await.unwrap();
    assert_eq!(v["ok"], true);
    assert_eq!(server.received_requests().await.unwrap().len(), 3);
}

#[tokio::test]
async fn gives_up_after_repeated_rate_limits() {
    let server = MockServer::start().await;
    Mock::given(path("/api/x"))
        .respond_with(
            ResponseTemplate::new(429)
                .set_body_json(json!({"error": "rate_limit", "retry_after": 0})),
        )
        .mount(&server)
        .await;
    let client = client(&server).await.build().unwrap();
    let err = client
        .get::<Value>("x", CachePolicy::Bypass)
        .await
        .unwrap_err();
    assert!(matches!(&err, ApiError::Api { status: 429, error, .. } if error == "rate_limit"));
    assert_eq!(server.received_requests().await.unwrap().len(), 4);
}

#[tokio::test]
async fn login_returns_a_redacted_session_token() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/farmer/login-token"))
        .and(body_string("login=me&password=pw&code=123456"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"farmer": {"id": 7}, "token": "session-secret"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/farmer/login-token"))
        .and(body_string("login=me&password=pw"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"error": "two_factor_required"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/farmer/disconnect"))
        .and(header("authorization", "Bearer session-secret"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server).await.build().unwrap();
    let err = client.login("me", "pw", None).await.unwrap_err();
    assert!(matches!(&err, ApiError::Api { error, .. } if error == "two_factor_required"));
    let login = client.login("me", "pw", Some("123456")).await.unwrap();
    assert_eq!(login.farmer["id"], 7);
    assert!(!format!("{login:?}").contains("session-secret"));
    assert_eq!(login.token.secret(), "session-secret");
    let session = client.with_token(Some(login.token), None);
    assert_eq!(session.base_url(), client.base_url());
    session.disconnect().await.unwrap();
}
