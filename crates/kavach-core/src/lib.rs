//! Shared domain types and deterministic starter detection logic.
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityEvent {
    pub event_id: Uuid,
    pub device_id: Uuid,
    pub event_type: String,
    pub observed_at: DateTime<Utc>,
    pub severity: Severity,
    pub summary: String,
    #[serde(default)]
    pub attributes: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventIngestRequest {
    pub events: Vec<SecurityEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Detection {
    pub rule_id: &'static str,
    pub severity: Severity,
    pub title: &'static str,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessment {
    pub score: u8,
    pub severity: Severity,
    pub rationale: &'static str,
}

/// Safe starter rules: flag suspicious signals for analyst review; do not execute
/// commands, kill processes, or quarantine files automatically.
pub fn evaluate_event(event: &SecurityEvent) -> Vec<Detection> {
    let mut out = Vec::new();
    let tokens = event
        .event_type
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>();
    let is_authentication = tokens.iter().any(|token| {
        matches!(
            token.as_str(),
            "auth" | "authentication" | "login" | "logon"
        )
    });
    let is_failure = tokens
        .iter()
        .any(|token| matches!(token.as_str(), "failure" | "failed" | "denied" | "rejected"));

    if is_authentication && is_failure {
        out.push(Detection {
            rule_id: "K360-AUTH-001",
            severity: Severity::Medium,
            title: "Authentication failure observed",
            rationale: "Review the reported source, account, and event context.".into(),
        });

        if event
            .attributes
            .get("failure_count")
            .and_then(Value::as_u64)
            .is_some_and(|count| count >= 5)
        {
            out.push(Detection {
                rule_id: "K360-AUTH-002",
                severity: Severity::High,
                title: "Repeated authentication failures reported",
                rationale: "The event reports at least five failures; verify the source count and its time window.".into(),
            });
        }
    }

    let malware_signal = tokens.iter().any(|token| token == "malware")
        && tokens
            .iter()
            .any(|token| matches!(token.as_str(), "detected" | "blocked" | "quarantined"));
    let tamper_signal = tokens.iter().any(|token| token == "tamper")
        && tokens
            .iter()
            .any(|token| matches!(token.as_str(), "detected" | "attempted" | "blocked"));
    let integrity_violation = tokens.iter().any(|token| token == "integrity")
        && tokens.iter().any(|token| token == "violation");

    if malware_signal || tamper_signal || integrity_violation {
        out.push(Detection {
            rule_id: "K360-ENDPOINT-001",
            severity: Severity::High,
            title: "Potential endpoint threat signal",
            rationale: "Validate the reported telemetry and investigate the affected device."
                .into(),
        });
    }
    out
}

/// Produces a deterministic, explainable score from the event and matching rules.
/// It is a triage signal, not a verified vulnerability or exploitability rating.
pub fn assess_event_risk(event: &SecurityEvent, detections: &[Detection]) -> RiskAssessment {
    let mut severity = event.severity;
    for detection in detections {
        if severity_rank(detection.severity) > severity_rank(severity) {
            severity = detection.severity;
        }
    }

    let score = match severity {
        Severity::Info => 0,
        Severity::Low => 20,
        Severity::Medium => 45,
        Severity::High => 70,
        Severity::Critical => 90,
    };

    RiskAssessment {
        score,
        severity,
        rationale:
            "Score is the highest severity supplied by the event or matched deterministic rules.",
    }
}

fn severity_rank(severity: Severity) -> u8 {
    match severity {
        Severity::Info => 0,
        Severity::Low => 1,
        Severity::Medium => 2,
        Severity::High => 3,
        Severity::Critical => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(event_type: &str, severity: Severity, attributes: Value) -> SecurityEvent {
        SecurityEvent {
            event_id: Uuid::nil(),
            device_id: Uuid::nil(),
            event_type: event_type.into(),
            observed_at: Utc::now(),
            severity,
            summary: "test".into(),
            attributes,
        }
    }

    #[test]
    fn flags_auth_failure_without_taking_action() {
        let event = event("authentication_failure", Severity::Low, Value::Null);
        let detections = evaluate_event(&event);
        assert_eq!(detections.len(), 1);
        assert_eq!(detections[0].rule_id, "K360-AUTH-001");
    }

    #[test]
    fn repeated_auth_failures_raise_high_risk() {
        let event = event(
            "login-failed",
            Severity::Low,
            serde_json::json!({"failure_count": 5}),
        );
        let detections = evaluate_event(&event);
        let risk = assess_event_risk(&event, &detections);

        assert_eq!(detections.len(), 2);
        assert_eq!(risk.score, 70);
        assert_eq!(risk.severity, Severity::High);
    }

    #[test]
    fn auth_failure_count_below_threshold_does_not_raise_repeated_failure_rule() {
        let event = event(
            "login-failed",
            Severity::Low,
            serde_json::json!({"failure_count": 4}),
        );
        let detections = evaluate_event(&event);

        assert_eq!(detections.len(), 1);
        assert_eq!(detections[0].rule_id, "K360-AUTH-001");
    }

    #[test]
    fn routine_malware_scan_is_not_treated_as_a_detection() {
        let event = event("malware_scan_completed", Severity::Info, Value::Null);
        assert!(evaluate_event(&event).is_empty());
    }

    #[test]
    fn risk_never_downgrades_event_severity() {
        let event = event("routine_check", Severity::Critical, Value::Null);
        let risk = assess_event_risk(&event, &[]);

        assert_eq!(risk.score, 90);
        assert_eq!(risk.severity, Severity::Critical);
    }
}
