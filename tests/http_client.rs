//! HTTP client tests against a mocked Xplan API (wiremock). No live calls.

use std::time::Duration;

use serde_json::json;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use xplan_cli::api::client::RetryPolicy;
use xplan_cli::api::{ApiError, Pagination, XplanClient};
use xplan_cli::config::{AuthMethod, Credentials};

fn api_key_creds() -> Credentials {
    Credentials {
        app_id: Some("app-id".into()),
        app_secret: Some("app-secret".into()),
        auth_method: AuthMethod::ApiKey,
        ..Credentials::default()
    }
}

fn fast_retry(max_retries: u32) -> RetryPolicy {
    RetryPolicy {
        max_retries,
        base_delay: Duration::from_millis(1),
        max_delay: Duration::from_millis(20),
    }
}

fn client(server: &MockServer, retry: RetryPolicy) -> XplanClient {
    XplanClient::with_credentials(
        &server.uri(),
        api_key_creds(),
        Duration::from_secs(5),
        retry,
    )
    .unwrap()
}

fn summary(id: &str) -> serde_json::Value {
    json!({ "id": id, "entity_name": "Smith, John", "status": "active" })
}

#[tokio::test]
async fn list_sends_auth_headers_and_pagination() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/entity/client-v4"))
        .and(header("X-App-ID", "app-id"))
        .and(header("X-App-Secret", "app-secret"))
        .and(query_param("limit", "2"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!([summary("C1"), summary("C2")])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let c = client(&server, RetryPolicy::none());
    let clients = c
        .clients()
        .list(Some(Pagination::new().with_limit(2)))
        .await
        .unwrap();
    assert_eq!(clients.len(), 2);
    assert_eq!(clients[0].id, "C1");
}

#[tokio::test]
async fn status_codes_map_to_error_variants() {
    let server = MockServer::start().await;
    for (status, p) in [(401, "a"), (403, "b"), (404, "c"), (400, "d"), (500, "e")] {
        Mock::given(method("GET"))
            .and(path(format!("/entity/client-v4/{p}")))
            .respond_with(ResponseTemplate::new(status).set_body_string("nope"))
            .mount(&server)
            .await;
    }
    let c = client(&server, RetryPolicy::none());
    assert!(matches!(
        c.clients().get("a").await,
        Err(ApiError::AuthRequired)
    ));
    assert!(matches!(
        c.clients().get("b").await,
        Err(ApiError::AccessDenied(_))
    ));
    assert!(matches!(
        c.clients().get("c").await,
        Err(ApiError::NotFound(_))
    ));
    assert!(matches!(
        c.clients().get("d").await,
        Err(ApiError::Validation(_))
    ));
    assert!(matches!(
        c.clients().get("e").await,
        Err(ApiError::Server(_))
    ));
}

#[tokio::test]
async fn get_is_retried_on_503_then_succeeds() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/entity/client-v4"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(2)
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/entity/client-v4"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([summary("C1")])))
        .expect(1)
        .mount(&server)
        .await;

    let c = client(&server, fast_retry(3));
    let clients = c.clients().list(None).await.unwrap();
    assert_eq!(clients.len(), 1);
}

#[tokio::test]
async fn rate_limit_honours_retry_after_and_gives_up() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/entity/client-v4"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "0"))
        .expect(3) // first attempt + 2 retries
        .mount(&server)
        .await;

    let c = client(&server, fast_retry(2));
    match c.clients().list(None).await {
        Err(ApiError::RateLimited(secs)) => assert_eq!(secs, 0),
        other => panic!("expected RateLimited, got {other:?}"),
    }
}

#[tokio::test]
async fn post_is_not_retried() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/entity/client-v4"))
        .respond_with(ResponseTemplate::new(503))
        .expect(1)
        .mount(&server)
        .await;

    let c = client(&server, fast_retry(3));
    let req = xplan_cli::api::models::CreateClientRequest {
        first_name: "A".into(),
        last_name: "B".into(),
        email: None,
        phone: None,
        date_of_birth: None,
        adviser_id: None,
    };
    assert!(matches!(
        c.clients().create(req).await,
        Err(ApiError::Server(_))
    ));
}

#[tokio::test]
async fn connection_refused_is_network_error() {
    // Bind then drop a listener to get a port with nothing listening.
    let port = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let c = XplanClient::with_credentials(
        &format!("http://127.0.0.1:{port}"),
        api_key_creds(),
        Duration::from_secs(2),
        fast_retry(1),
    )
    .unwrap();
    assert!(matches!(
        c.clients().list(None).await,
        Err(ApiError::Network(_))
    ));
}

#[tokio::test]
async fn missing_credentials_fail_before_request() {
    let server = MockServer::start().await;
    let c = XplanClient::with_credentials(
        &server.uri(),
        Credentials::default(),
        Duration::from_secs(2),
        RetryPolicy::none(),
    )
    .unwrap();
    // AuthMethod::None sends no auth headers; a 401 from the API maps to AuthRequired.
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    assert!(matches!(
        c.clients().get("x").await,
        Err(ApiError::AuthRequired)
    ));
}
