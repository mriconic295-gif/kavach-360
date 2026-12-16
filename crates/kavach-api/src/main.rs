use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use kavach_core::{assess_event_risk, evaluate_event, EventIngestRequest};
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::{env, net::SocketAddr};
use tower_http::trace::TraceLayer;
use tracing::{error, info};
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    db: PgPool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            env::var("RUST_LOG").unwrap_or_else(|_| "kavach_api=info,tower_http=info".into()),
        )
        .init();
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL is required; use Supabase PostgreSQL connection string");
    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    let state = AppState { db };
    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/events", post(ingest_events))
        .route("/v1/devices/:device_id/heartbeat", post(heartbeat))
        .with_state(state)
        .layer(TraceLayer::new_for_http());
    let addr: SocketAddr = env::var("BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8080".into())
        .parse()?;
    info!(%addr, "KAVACH 360 API starting");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> Json<Value> {
    Json(json!({"status":"ok", "service":"kavach360-api"}))
}

async fn ingest_events(
    State(state): State<AppState>,
    Json(payload): Json<EventIngestRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, String)> {
    if payload.events.is_empty() || payload.events.len() > 500 {
        return Err((
            StatusCode::BAD_REQUEST,
            "events must contain 1..=500 items".into(),
        ));
    }

    let mut transaction = state.db.begin().await.map_err(|error| {
        error!(%error, "event transaction could not start");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "event persistence failed".into(),
        )
    })?;
    let mut inserted = 0usize;
    let mut alerts_inserted = 0usize;
    let mut detections = Vec::new();
    let mut assessments = Vec::new();
    for event in payload.events {
        let matches = evaluate_event(&event);
        let risk = assess_event_risk(&event, &matches);
        let inserted_event = sqlx::query_scalar::<_, Uuid>(
            "INSERT INTO security_events (event_id, device_id, event_type, observed_at, severity, summary, attributes) VALUES ($1,$2,$3,$4,$5,$6,$7) ON CONFLICT (event_id) DO NOTHING RETURNING event_id"
        )
        .bind(event.event_id)
        .bind(event.device_id)
        .bind(&event.event_type)
        .bind(event.observed_at)
        .bind(format!("{:?}", event.severity).to_lowercase())
        .bind(&event.summary)
        .bind(&event.attributes)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|error| {
            error!(%error, event_id=%event.event_id, "event insert failed");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "event persistence failed".into(),
            )
        })?;

        if inserted_event.is_none() {
            continue;
        }

        inserted += 1;
        for detection in &matches {
            let result = sqlx::query(
                "INSERT INTO alerts (organization_id, device_id, event_id, rule_id, severity, title) SELECT organization_id, id, $2, $3, $4, $5 FROM devices WHERE id = $1 ON CONFLICT (event_id, rule_id) WHERE event_id IS NOT NULL DO NOTHING"
            )
            .bind(event.device_id)
            .bind(event.event_id)
            .bind(detection.rule_id)
            .bind(format!("{:?}", detection.severity).to_lowercase())
            .bind(detection.title)
            .execute(&mut *transaction)
            .await
            .map_err(|error| {
                error!(%error, event_id=%event.event_id, rule_id=detection.rule_id, "alert insert failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "alert persistence failed".into(),
                )
            })?;
            alerts_inserted += result.rows_affected() as usize;
        }

        assessments.push(json!({
            "event_id": event.event_id,
            "risk_score": risk.score,
            "severity": format!("{:?}", risk.severity).to_lowercase(),
            "rationale": risk.rationale,
        }));
        for detection in matches {
            detections.push(json!({
                "event_id": event.event_id,
                "rule_id": detection.rule_id,
                "severity": format!("{:?}", detection.severity).to_lowercase(),
                "title": detection.title,
                "rationale": detection.rationale,
            }));
        }
    }
    transaction.commit().await.map_err(|error| {
        error!(%error, "event transaction could not commit");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "event persistence failed".into(),
        )
    })?;

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({
            "inserted": inserted,
            "alerts_inserted": alerts_inserted,
            "assessments": assessments,
            "detections": detections,
        })),
    ))
}

async fn heartbeat(
    State(state): State<AppState>,
    axum::extract::Path(device_id): axum::extract::Path<Uuid>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let result =
        sqlx::query("UPDATE devices SET last_seen_at = now(), updated_at = now() WHERE id = $1")
            .bind(device_id)
            .execute(&state.db)
            .await
            .map_err(|e| {
                error!(error=%e, "heartbeat update failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "heartbeat failed".into())
            })?;
    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "device not found".into()));
    }
    Ok(Json(json!({"accepted":true,"device_id":device_id})))
}
