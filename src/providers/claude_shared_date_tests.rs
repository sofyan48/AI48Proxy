use super::*;

#[test]
fn shared_date_block_retains_prompt_metadata_and_fingerprint() {
    let prefix = format!("{DATE_PREFIX}2026-07-31.\n</system-reminder>\r\n");
    let prompt = "  retain <tags> & user prompt";
    for model in ["claude-sonnet-5", "claude-opus-4-6"] {
        let mut body = json!({"model":model,"messages":[{"role":"user","content":[
            {"type":"tool_result","tool_use_id":"t1","content":"ok"},
            {"type":"text","text":format!("{prefix}{prefix}{prompt}"),"extra":"keep","cache_control":{"type":"ephemeral","ttl":"1h"}}
        ]}]});
        cloak(&mut body, false, "2026-08-01").unwrap();
        assert_eq!(body["messages"][0]["content"][0]["type"], "tool_result");
        assert_eq!(body["messages"][0]["content"][2]["text"], prompt);
        assert_eq!(body["messages"][0]["content"][2]["extra"], "keep");
        assert_eq!(
            body["messages"][0]["content"][2]["cache_control"]["ttl"],
            "1h"
        );
        let expected = fingerprint(prompt, "2.1.321");
        assert!(
            body["system"][0]["text"]
                .as_str()
                .unwrap()
                .contains(&format!("2.1.321.{expected};"))
        );
        let once = body.clone();
        cloak(&mut body, false, "2026-08-01").unwrap();
        assert_eq!(body, once);
    }
}

#[test]
fn unclosed_date_prefix_never_discards_user_text() {
    let text = format!("{DATE_PREFIX}2026-07-31.\nkeep prompt");
    let mut body = json!({"model":"claude-sonnet-5","messages":[{"role":"user","content":[{"type":"text","text":text}]}]});
    cloak(&mut body, false, "2026-08-01").unwrap();
    assert_eq!(body["messages"][0]["content"][1]["text"], text);
}
