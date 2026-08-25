pub mod buffer;
pub mod storage;

pub use buffer::IngestionPipeline;
pub use storage::{MemorySink, StorageSink};

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use homeforge_common::IngestPayload;
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::time::sleep;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_ingestion_pipeline_batching() {
        let storage = Arc::new(MemorySink::new());
        let (pipeline, _handle) = IngestionPipeline::new(storage.clone(), 500);

        let sample = IngestPayload {
            task_id: Uuid::new_v4(),
            source_url: "https://example.com".into(),
            node_id: "test-node".into(),
            scraped_at: Utc::now(),
            status_code: 200,
            execution_duration_ms: 45,
            payload_type: "json".into(),
            data: serde_json::json!({"test": true}),
            raw_blob_ref: None,
        };

        pipeline.push(sample.clone()).await.expect("Push failed");

        // Wait for buffer flush ticker
        sleep(Duration::from_millis(600)).await;

        let records = pipeline.query_recent(10).await.expect("Query failed");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].source_url, "https://example.com");
    }
}
