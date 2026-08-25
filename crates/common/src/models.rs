use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Hardware and load telemetry for a homelab node (server or legacy scraper)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeTelemetry {
    pub node_id: String,
    pub hostname: String,
    pub role: NodeRole,
    pub cpu_count: usize,
    pub cpu_load_avg_1m: f32,
    pub memory_total_mb: u64,
    pub memory_used_mb: u64,
    pub memory_available_mb: u64,
    pub temperature_celsius: Option<f32>,
    pub running_workers: usize,
    pub max_worker_capacity: usize,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeRole {
    CoreServer,
    LegacyScraper,
    StorageNode,
    EdgeGateway,
}

/// A distributed scraping task definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScraperTask {
    pub task_id: Uuid,
    pub target_url: String,
    pub parser_type: ParserType,
    pub priority: TaskPriority,
    pub max_cpu_percent: u8,
    pub max_memory_mb: u32,
    pub timeout_seconds: u64,
    pub custom_headers: Option<std::collections::HashMap<String, String>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParserType {
    /// High-speed native HTTP parser (minimal CPU/RAM for legacy nodes)
    NativeHttp,
    /// Headless browser renderer (reserved for high-memory nodes only)
    HeadlessBrowser,
    /// API / JSON Endpoint extractor
    ApiStream,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Urgent = 3,
}

/// Payload submitted by a scraper agent to the API Gateway
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestPayload {
    pub task_id: Uuid,
    pub source_url: String,
    pub node_id: String,
    pub scraped_at: DateTime<Utc>,
    pub status_code: u16,
    pub execution_duration_ms: u64,
    pub payload_type: String,
    pub data: serde_json::Value,
    pub raw_blob_ref: Option<String>,
}

/// Acknowledgment response for ingested data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestAck {
    pub status: String,
    pub task_id: Uuid,
    pub batch_id: String,
    pub timestamp: DateTime<Utc>,
}
