use ai48proxy::{config::Config, home::client::Selection, providers};
use http::{HeaderMap, HeaderValue};
use serde_json::json;

#[test]
fn codex_exclude_headers_preserve_repeated_values_and_operator_precedence() {
    let config =
        Config::parse(b"credential-concurrency: {lifecycle-config-revision: 7}\n").unwrap();
    for websocket in [false, true] {
        for custom in [false, true] {
            let mut auth = json!({"metadata":{"access_token":"fixture"}});
            if custom {
                auth["attributes"] = json!({"header:X-Codex-Exclude":"operator"});
            }
            let selected: Selection = serde_json::from_value(
                json!({"provider":"codex","model":"upstream","auth_index":"fixture","auth":auth}),
            )
            .unwrap();
            let mut incoming = HeaderMap::new();
            for name in ["X-Codex-Exclude", "X-Codex-Exclude-Stream-Fields"] {
                for value in ["first", "  ", "second"] {
                    incoming.append(
                        http::header::HeaderName::from_bytes(name.as_bytes()).unwrap(),
                        HeaderValue::from_static(value),
                    );
                }
            }
            incoming.insert("Thread-Id", HeaderValue::from_static("caller-thread"));
            let body = json!({"input":"hi"});
            let request = if websocket {
                providers::codex::websocket::prepare(&config, &selected, &incoming, body).unwrap()
            } else {
                providers::prepare(&config, &selected, "/v1/responses", &incoming, body, false)
                    .unwrap()
                    .request
                    .build()
                    .unwrap()
            };
            for name in ["x-codex-exclude", "x-codex-exclude-stream-fields"] {
                let values: Vec<_> = request
                    .headers()
                    .get_all(name)
                    .iter()
                    .map(|v| v.to_str().unwrap())
                    .collect();
                assert_eq!(
                    values,
                    if custom && name == "x-codex-exclude" {
                        vec!["operator"]
                    } else {
                        vec!["first", "second"]
                    }
                );
            }
            assert_eq!(request.headers()["thread-id"], "caller-thread");
            assert!(!request.headers().contains_key("x-arbitrary-secret"));
        }
    }
}
