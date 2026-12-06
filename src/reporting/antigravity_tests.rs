use super::*;
use crate::reporting::{UsageRecord, usage_payload};

fn observed_record(status: u16, body: &Value, header: &str) -> UsageRecord {
    let mut record = UsageRecord {
        execution_id: "antigravity-failure".into(),
        provider: "antigravity".into(),
        ..Default::default()
    };
    record.upstream_failure(status, body);
    let mut headers = HeaderMap::new();
    if !header.is_empty() {
        headers.insert("retry-after", header.parse().unwrap());
    }
    record.antigravity_retry_headers(
        body,
        &headers,
        DateTime::from_timestamp(1_700_000_000, 0).unwrap(),
    );
    record
}

#[test]
fn antigravity_retry_precedence_zero_and_header_dates() {
    for (body, header, expected) in [
        (json!({}), "17", Some("17s")),
        (json!({}), "0", Some("0s")),
        (json!({}), "Tue, 14 Nov 2023 22:15:00 GMT", Some("100s")),
        (json!({}), "Tue, 14 Nov 2023 22:13:20 GMT", None),
        (json!({}), "-1", None),
        (json!({}), "NaN", None),
        (json!({}), "PRIVATE_TOKEN", None),
        (
            json!({"error":{"details":[{"@type":RETRY_INFO,"retryDelay":"0s"}]}}),
            "99",
            Some("0s"),
        ),
        (
            json!({"error":{"details":[{"@type":RETRY_INFO,"retryDelay":"2.5s"}]}}),
            "0",
            Some("2.5s"),
        ),
        (
            json!({"error":{"details":[{"@type":RETRY_INFO,"retryDelay":"-1s"}]}}),
            "8",
            Some("8s"),
        ),
        (
            json!({"error":{"message":"PRIVATE_TOKEN retry in 1m2.5s"}}),
            "99",
            Some("62.5s"),
        ),
        (
            json!([{ "error":{"details":[{"@type":RETRY_INFO,"retryDelay":"0s"}]}}]),
            "99",
            Some("0s"),
        ),
        (
            json!({"error":{"details":[{"@type":"type.googleapis.com/google.rpc.ErrorInfo","metadata":{"quotaResetDelay":"3s","token":"PRIVATE_TOKEN"}}]}}),
            "99",
            Some("3s"),
        ),
    ] {
        let record = observed_record(429, &body, header);
        let canonical: Value = serde_json::from_str(&record.fail_body).unwrap_or_default();
        assert_eq!(
            canonical
                .pointer("/error/details/0/retryDelay")
                .and_then(Value::as_str),
            expected,
            "{body} / {header}"
        );
        assert!(!record.fail_body.contains("PRIVATE_TOKEN"));
        let mut repeated = UsageRecord {
            provider: "antigravity".into(),
            ..Default::default()
        };
        repeated.upstream_failure(429, &canonical);
        assert_eq!(record.fail_body, repeated.fail_body);
    }
}

#[test]
fn antigravity_validation_is_private_guarded_and_idempotent() {
    for body in [
        json!({"error":{"code":403,"details":[{"reason":" validation_required ","metadata":{"token":"PRIVATE_TOKEN"}}]}}),
        json!({"response":{"error":{"details":[{"reason":"VALIDATION_REQUIRED"}]}}}),
        json!({"status":"VALIDATION_REQUIRED"}),
        json!({"error":{"message":"PRIVATE_TOKEN VALIDATION_REQUIRED"}}),
        json!("PRIVATE_TOKEN VALIDATION_REQUIRED"),
    ] {
        let record = observed_record(403, &body, "");
        assert_eq!(record.fail_body, canonical_validation());
        assert!(
            !usage_payload(&record)
                .unwrap()
                .to_string()
                .contains("PRIVATE_TOKEN")
        );
        assert!(record.antigravity_pool_rejected());
        assert_eq!(
            observed_record(403, &serde_json::from_str(&record.fail_body).unwrap(), "").fail_body,
            canonical_validation()
        );
    }
    for body in [
        json!({"error":{"message":"VALIDATION_REQUIRED", "details":[{"reason":"INSUFFICIENT_SCOPE"}]}}),
        json!({"error":{"message":"denied", "details":[{"reason":"OTHER","metadata":{"validation_required":true}}]}}),
        json!({"error":{"message":"denied"}}),
    ] {
        assert!(observed_record(403, &body, "").fail_body.is_empty());
    }
    assert!(
        observed_record(401, &json!("VALIDATION_REQUIRED"), "")
            .fail_body
            .is_empty()
    );
}
