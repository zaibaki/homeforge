use async_trait::async_trait;
use homeforge_common::{IngestPayload, Result};
use std::sync::Arc;
use tokio::sync::RwLock;

#[async_trait]
pub trait StorageSink: Send + Sync {
    async fn save_batch(&self, batch: &[IngestPayload]) -> Result<()>;
    async fn query_records(&self, limit: usize) -> Result<Vec<IngestPayload>>;
}

/// Thread-safe in-memory storage sink with rolling buffer
#[derive(Clone, Default)]
pub struct MemorySink {
    records: Arc<RwLock<Vec<IngestPayload>>>,
}

impl MemorySink {
    pub fn new() -> Self {
        Self {
            records: Arc::new(RwLock::new(Vec::new())),
        }
    }
}

#[async_trait]
impl StorageSink for MemorySink {
    async fn save_batch(&self, batch: &[IngestPayload]) -> Result<()> {
        let mut guard = self.records.write().await;
        guard.extend(batch.iter().cloned());
        tracing::info!(batch_size = batch.len(), "Persisted batch to memory sink");
        Ok(())
    }

    async fn query_records(&self, limit: usize) -> Result<Vec<IngestPayload>> {
        let guard = self.records.read().await;
        let count = guard.len().min(limit);
        Ok(guard[guard.len().saturating_sub(count)..].to_vec())
    }
}
