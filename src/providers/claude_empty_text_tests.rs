use super::*;
use crate::{config::Config, home::client::Selection, providers};

#[test]
fn empty_text_preserves_whitespace_tools_and_unrelated_empty_values() {
    let mut body = json!({"messages":[
        {"role":"assistant","content":[{"type":"text","text":""}]},
        {"role":"assistant","content":[]},
        {"role":"user","content":[{"type":"text","text":""}]},
        {"role":"assistant","content":[{"type":"text","text":""},
            {"type":"text","text":"  "},{"type":"tool_use","input":{"text":""}},
            {"type":"thinking","thinking":"plan","signature":"keep"}]}
    ]});
    strip_empty_anthropic_text(&mut body, "https://api.anthropic.com/v1");
    assert_eq!(body["messages"].as_array().unwrap().len(), 3);
    assert_eq!(body["messages"][0]["content"], json!([]));
    assert_eq!(body["messages"][1]["content"], json!([]));
    assert_eq!(
        body["messages"][2]["content"],
        json!([
            {"type":"text","text":"  "},{"type":"tool_use","input":{"text":""}},
            {"type":"thinking","thinking":"plan","signature":"keep"}
        ])
    );
}

#[test]
fn empty_text_payload_override_remains_final() {
    let selection: Selection = serde_json::from_value(json!({
        "provider":"claude","model":"claude-haiku-5-5","auth_index":"home-selected",
        "auth":{"attributes":{"api_key":"test-only"}}
    }))
    .unwrap();
    let config = Config::parse(b"credential-concurrency: {lifecycle-config-revision: 7}\npayload:\n  override:\n    - models: [{name: 'claude-haiku-5-5', protocol: claude}]\n      params:\n        messages.1.content: [{type: text, text: ''}]\n").unwrap();
    let request = providers::prepare(
        &config,
        &selection,
        "/v1/messages",
        &HeaderMap::new(),
        json!({"max_tokens":16,"messages":[{"role":"user","content":"hello"},
            {"role":"assistant","content":[{"type":"text","text":""}]},
            {"role":"user","content":"again"}]}),
        false,
    )
    .unwrap()
    .request
    .build()
    .unwrap();
    let result: Value =
        serde_json::from_slice(request.body().unwrap().as_bytes().unwrap()).unwrap();
    assert_eq!(result["messages"].as_array().unwrap().len(), 2);
    assert_eq!(
        result["messages"][1]["content"],
        json!([{"type":"text","text":""}])
    );
}

#[test]
fn empty_text_only_changes_official_anthropic() {
    for base in [
        "https://api.anthropic.com",
        "https://gateway.example.com",
        "https://api.anthropic.com.example.com",
    ] {
        for stream in [false, true] {
            let selection: Selection = serde_json::from_value(json!({
                "provider":"claude", "model":"claude-sonnet-4-5", "auth_index":"home-selected",
                "auth":{"attributes":{"api_key":"test-only", "base_url":base}}
            }))
            .unwrap();
            let body = json!({"messages":[
                {"role":"user","content":"hello"},
                {"role":"assistant","content":[{"type":"text","text":""}]},
                {"role":"user","content":"again"}], "max_tokens":16});
            let config =
                Config::parse(b"credential-concurrency: {lifecycle-config-revision: 7}\n").unwrap();
            let request = providers::prepare(
                &config,
                &selection,
                "/v1/messages",
                &HeaderMap::new(),
                body,
                stream,
            )
            .unwrap()
            .request
            .build()
            .unwrap();
            let result: Value =
                serde_json::from_slice(request.body().unwrap().as_bytes().unwrap()).unwrap();
            assert_eq!(
                result["messages"].as_array().unwrap().len(),
                if base == "https://api.anthropic.com" {
                    2
                } else {
                    3
                }
            );
            assert_eq!(result["stream"], stream);
        }
    }
}
