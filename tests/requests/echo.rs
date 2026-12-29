use axum::http::StatusCode;
use loco_rs::testing::prelude::*;
use rust_echo::{app::App, controllers::echo::Echo};

#[tokio::test]
async fn test_root_path_get() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/").await;

        assert_eq!(res.status_code(), StatusCode::OK);
        let echo_res: Echo = res.json();
        assert_eq!(echo_res.method, "GET");
        assert_eq!(echo_res.path, "/");
        assert!(echo_res.body.is_empty());
        assert!(echo_res.parsed.is_null());
    })
    .await;
}

#[tokio::test]
async fn test_nested_path_get() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/foo/bar/baz/qux").await;

        assert_eq!(res.status_code(), StatusCode::OK);
        let echo_res: Echo = res.json();
        assert_eq!(echo_res.method, "GET");
        assert_eq!(echo_res.path, "/foo/bar/baz/qux");
    })
    .await;
}

#[tokio::test]
async fn test_query_parameters() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request
            .get("/echo?foo=bar&baz=qux&foo=another")
            .await;

        assert_eq!(res.status_code(), StatusCode::OK);
        let echo_res: Echo = res.json();
        assert_eq!(echo_res.path, "/echo");
        assert_eq!(
            echo_res.params.get("foo").unwrap(),
            &vec!["bar".to_string(), "another".to_string()]
        );
        assert_eq!(
            echo_res.params.get("baz").unwrap(),
            &vec!["qux".to_string()]
        );
    })
    .await;
}

#[tokio::test]
async fn test_http_methods() {
    request::<App, _, _>(|request, _ctx| async move {
        for method in &["POST", "PUT", "DELETE", "PATCH"] {
            let res = match *method {
                "POST" => request.post("/").await,
                "PUT" => request.put("/").await,
                "DELETE" => request.delete("/").await,
                "PATCH" => request.patch("/").await,
                _ => unreachable!(),
            };

            assert_eq!(res.status_code(), StatusCode::OK);
            let echo_res: Echo = res.json();
            assert_eq!(echo_res.method, *method);
            assert_eq!(echo_res.path, "/");
        }
    })
    .await;
}

#[tokio::test]
async fn test_custom_headers() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request
            .get("/")
            .add_header("X-Custom-Echo-Header", "hello-world")
            .await;

        assert_eq!(res.status_code(), StatusCode::OK);
        let echo_res: Echo = res.json();
        assert_eq!(
            echo_res
                .headers
                .get("x-custom-echo-header")
                .map(|s| s.as_str()),
            Some("hello-world")
        );
    })
    .await;
}

#[tokio::test]
async fn test_post_json_payload() {
    request::<App, _, _>(|request, _ctx| async move {
        let payload = serde_json::json!({
            "message": "test echo body",
            "number": 12345,
            "nested": {
                "status": true
            }
        });

        let res = request.post("/submit").json(&payload).await;

        assert_eq!(res.status_code(), StatusCode::OK);
        let echo_res: Echo = res.json();
        assert_eq!(echo_res.method, "POST");
        assert_eq!(echo_res.path, "/submit");
        assert_eq!(echo_res.parsed, payload);
        assert!(echo_res.body.contains("test echo body"));
    })
    .await;
}

#[tokio::test]
async fn test_post_plain_text_payload() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request
            .post("/raw")
            .content_type("text/plain")
            .text("hello plain text")
            .await;

        assert_eq!(res.status_code(), StatusCode::OK);
        let echo_res: Echo = res.json();
        assert_eq!(echo_res.method, "POST");
        assert_eq!(echo_res.path, "/raw");
        assert_eq!(echo_res.body, "hello plain text");
        assert!(echo_res.parsed.is_null());
    })
    .await;
}

#[tokio::test]
async fn test_health_and_monitoring_endpoints() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/health").await;
        assert_eq!(res.status_code(), StatusCode::OK);
        let echo_res: Echo = res.json();
        assert_eq!(echo_res.path, "/health");

        let ping = request.get("/_ping").await;
        assert_eq!(ping.status_code(), StatusCode::OK);
        assert_eq!(ping.json::<serde_json::Value>()["ok"], true);

        let health = request.get("/_health").await;
        assert_eq!(health.status_code(), StatusCode::OK);
        assert_eq!(health.json::<serde_json::Value>()["ok"], true);

        let readiness = request.get("/_readiness").await;
        assert_eq!(readiness.status_code(), StatusCode::OK);
        assert_eq!(readiness.json::<serde_json::Value>()["ok"], true);
    })
    .await;
}
