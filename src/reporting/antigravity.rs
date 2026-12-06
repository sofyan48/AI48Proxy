//! Closed Antigravity failure hints. Provider text is inspected, never retained.
use chrono::{DateTime, Utc};
use http::HeaderMap;
use serde_json::{Value, json};
use std::{sync::OnceLock, time::Duration};

#[cfg(test)]
#[path = "antigravity_tests.rs"]
mod tests;

const RETRY_INFO: &str = "type.googleapis.com/google.rpc.RetryInfo";

fn duration(raw: &str) -> Option<Duration> {
    let raw = raw.trim().to_ascii_lowercase();
    if raw.starts_with('-') {
        return None;
    }
    crate::config::parse_go_duration(&raw).ok()
}

pub(super) fn retry_delay(
    body: &Value,
    headers: &HeaderMap,
    now: DateTime<Utc>,
) -> Option<Duration> {
    let error = body.get("error").or_else(|| body.pointer("/0/error"));
    let details = error
        .and_then(|error| error.get("details"))
        .and_then(Value::as_array);
    for (kind, pointer) in [
        (RETRY_INFO, "/retryDelay"),
        (
            "type.googleapis.com/google.rpc.ErrorInfo",
            "/metadata/quotaResetDelay",
        ),
    ] {
        if let Some(delay) = details.into_iter().flatten().find_map(|detail| {
            (detail.get("@type").and_then(Value::as_str) == Some(kind))
                .then(|| {
                    detail
                        .pointer(pointer)
                        .and_then(Value::as_str)
                        .and_then(duration)
                })
                .flatten()
        }) {
            return Some(delay);
        }
    }
    static MESSAGE: OnceLock<regex::Regex> = OnceLock::new();
    let pattern = MESSAGE.get_or_init(|| {
        regex::Regex::new(r"(?i)\b(?:after|retry\s+in)\s+(\d+(?:\.\d+)?(?:h|ms|m|s)(?:\d+(?:\.\d+)?(?:ms|m|s))*)\b")
            .expect("constant retry pattern")
    });
    if let Some(message) = error
        .and_then(|error| error.get("message"))
        .and_then(Value::as_str)
        && let Some(delay) = pattern
            .captures_iter(message)
            .find_map(|capture| duration(&capture[1]))
    {
        return Some(delay);
    }
    let raw = headers.get("retry-after")?.to_str().ok()?.trim();
    if let Ok(seconds) = raw.parse::<i64>() {
        return (seconds >= 0).then(|| {
            Duration::from_secs(seconds as u64).min(Duration::from_nanos(i64::MAX as u64))
        });
    }
    let deadline = DateTime::parse_from_rfc2822(raw).ok()?;
    let delay = deadline.signed_duration_since(now).to_std().ok()?;
    (!delay.is_zero()).then_some(delay.min(Duration::from_nanos(i64::MAX as u64)))
}

pub(super) fn retry_detail(delay: Duration) -> Value {
    // Decimal seconds are accepted by Home and retain explicit zero and nanoseconds.
    let seconds = if delay.subsec_nanos() == 0 {
        delay.as_secs().to_string()
    } else {
        format!("{}.{:09}", delay.as_secs(), delay.subsec_nanos())
            .trim_end_matches('0')
            .to_owned()
    };
    json!({"@type": RETRY_INFO, "retryDelay": format!("{seconds}s")})
}

pub(super) fn validation_body(body: &Value) -> Option<String> {
    fn matches(value: Option<&Value>) -> bool {
        value
            .and_then(Value::as_str)
            .is_some_and(|text| text.trim().eq_ignore_ascii_case("VALIDATION_REQUIRED"))
    }
    let mut other_reason = false;
    for pointer in ["/error/details", "/details", "/response/error/details"] {
        for detail in body
            .pointer(pointer)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if matches(detail.get("reason")) {
                return Some(canonical_validation());
            }
            other_reason |= detail
                .get("reason")
                .and_then(Value::as_str)
                .is_some_and(|reason| !reason.trim().is_empty());
        }
    }
    for root in ["/error", "", "/response/error"] {
        for field in ["code", "type", "status"] {
            if matches(body.pointer(&format!("{root}/{field}"))) {
                return Some(canonical_validation());
            }
        }
    }
    let text_match = |text: &str| text.to_ascii_uppercase().contains("VALIDATION_REQUIRED");
    let message_match = !other_reason
        && ["/error/message", "/message", "/response/error/message"]
            .iter()
            .any(|pointer| {
                body.pointer(pointer)
                    .and_then(Value::as_str)
                    .is_some_and(text_match)
            });
    (message_match || body.as_str().is_some_and(text_match)).then(canonical_validation)
}

fn canonical_validation() -> String {
    json!({"error":{"code":403,"status":"PERMISSION_DENIED","details":[{
        "@type":"type.googleapis.com/google.rpc.ErrorInfo", "reason":"VALIDATION_REQUIRED"
    }]}})
    .to_string()
}
