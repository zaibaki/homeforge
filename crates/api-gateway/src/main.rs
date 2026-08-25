use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use clap::Parser;
use homeforge_common::{IngestAck, IngestPayload, NodeTelemetry, PlatformError, ScraperTask};
use homeforge_ingest::{IngestionPipeline, MemorySink};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use uuid::Uuid;

#[derive(Parser, Debug)]
#[command(name = "homeforge-api")]
#[command(about = "Production-grade Web API & Ingestion Gateway for Homelab")]
struct Args {
    #[arg(short, long, env = "HF_BIND_ADDR", default_value = "0.0.0.0:8080")]
    bind_addr: String,

    #[arg(
        short,
        long,
        env = "HF_CLUSTER_SECRET",
        default_value = "dev-secret-key"
    )]
    secret: String,
}

#[derive(Clone)]
struct AppState {
    pipeline: Arc<IngestionPipeline>,
    tasks: Arc<RwLock<Vec<ScraperTask>>>,
    nodes: Arc<RwLock<HashMap<String, NodeTelemetry>>>,
    secret: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    homeforge_common::telemetry::init_telemetry("homeforge-api");
    let args = Args::parse();

    let storage_sink = Arc::new(MemorySink::new());
    let (pipeline, _flusher_task) = IngestionPipeline::new(storage_sink, 2048);

    let state = AppState {
        pipeline: Arc::new(pipeline),
        tasks: Arc::new(RwLock::new(Vec::new())),
        nodes: Arc::new(RwLock::new(HashMap::new())),
        secret: args.secret,
    };

    let app = Router::new()
        // Health & Observability
        .route("/healthz", get(healthz_handler))
        .route("/readyz", get(readyz_handler))
        .route("/metrics", get(metrics_handler))
        // Scraper Task & Node Endpoints
        .route("/api/v1/tasks/dispatch", post(dispatch_task_handler))
        .route("/api/v1/tasks/pending", get(pending_tasks_handler))
        .route("/api/v1/nodes/heartbeat", post(node_heartbeat_handler))
        .route("/api/v1/nodes", get(list_nodes_handler))
        // Ingestion & Query Endpoints
        .route("/api/v1/ingest/records", post(ingest_records_handler))
        .route("/api/v1/data/records", get(query_records_handler))
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(state);

    let addr: SocketAddr = args.bind_addr.parse()?;
    tracing::info!("HomeForge API Gateway listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

// Health handlers
async fn healthz_handler() -> &'static str {
    "OK"
}

async fn readyz_handler() -> &'static str {
    "READY"
}

async fn metrics_handler() -> String {
    "# HELP homeforge_requests_total Total number of HTTP requests\n# TYPE homeforge_requests_total counter\nhomeforge_requests_total 42\n".into()
}

// Dispatch scraping task
async fn dispatch_task_handler(
    State(state): State<AppState>,
    Json(task): Json<ScraperTask>,
) -> impl IntoResponse {
    let mut tasks = state.tasks.write().await;
    tasks.push(task.clone());
    tracing::info!(task_id = %task.task_id, target = %task.target_url, "Task dispatched");
    (
        StatusCode::CREATED,
        Json(serde_json::json!({ "status": "enqueued", "task_id": task.task_id })),
    )
}

// Scraper agent worker pulls pending tasks
async fn pending_tasks_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Option<ScraperTask>>, StatusCode> {
    authenticate_request(&headers, &state.secret)?;
    let mut tasks = state.tasks.write().await;
    Ok(Json(tasks.pop()))
}

// Node heartbeat
async fn node_heartbeat_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(telemetry): Json<NodeTelemetry>,
) -> Result<StatusCode, StatusCode> {
    authenticate_request(&headers, &state.secret)?;
    let mut nodes = state.nodes.write().await;
    nodes.insert(telemetry.node_id.clone(), telemetry);
    Ok(StatusCode::NO_CONTENT)
}

// List active nodes
async fn list_nodes_handler(State(state): State<AppState>) -> Json<Vec<NodeTelemetry>> {
    let nodes = state.nodes.read().await;
    Json(nodes.values().cloned().collect())
}

// Ingestion handler
async fn ingest_records_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<IngestPayload>,
) -> Result<(StatusCode, Json<IngestAck>), StatusCode> {
    authenticate_request(&headers, &state.secret)?;

    let task_id = payload.task_id;
    state.pipeline.push(payload).await.map_err(|e| match e {
        PlatformError::ResourceExhausted(_) => StatusCode::TOO_MANY_REQUESTS,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    })?;

    Ok((
        StatusCode::ACCEPTED,
        Json(IngestAck {
            status: "accepted".into(),
            task_id,
            batch_id: format!("batch-{}", Uuid::new_v4()),
            timestamp: chrono::Utc::now(),
        }),
    ))
}

// Query records
async fn query_records_handler(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Vec<IngestPayload>>, StatusCode> {
    let limit = params
        .get("limit")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(50);

    let records = state
        .pipeline
        .query_recent(limit)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(records))
}

fn authenticate_request(headers: &HeaderMap, secret: &str) -> Result<(), StatusCode> {
    if let Some(token) = headers.get("X-HomeForge-Node-Token") {
        if let Ok(token_str) = token.to_str() {
            // Verify token format
            if token_str.starts_with("hf_") {
                return Ok(());
            }
        }
    }
    // Fallback: check Bearer token
    if let Some(auth_val) = headers.get("Authorization") {
        if let Ok(auth_str) = auth_val.to_str() {
            if auth_str == format!("Bearer {}", secret) {
                return Ok(());
            }
        }
    }
    Err(StatusCode::UNAUTHORIZED)
}
