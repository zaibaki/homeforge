use crate::storage::StorageSink;
use homeforge_common::{IngestPayload, Result};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::interval;

pub struct IngestionPipeline {
    sender: mpsc::Sender<IngestPayload>,
    storage: Arc<dyn StorageSink>,
}

impl IngestionPipeline {
    pub fn new(
        storage: Arc<dyn StorageSink>,
        capacity: usize,
    ) -> (Self, tokio::task::JoinHandle<()>) {
        let (sender, mut receiver) = mpsc::channel::<IngestPayload>(capacity);
        let sink = storage.clone();

        let handle = tokio::spawn(async move {
            let mut buffer = Vec::with_capacity(100);
            let mut flush_ticker = interval(Duration::from_millis(500));

            loop {
                tokio::select! {
                    Some(item) = receiver.recv() => {
                        buffer.push(item);
                        if buffer.len() >= 100 {
                            let batch = std::mem::take(&mut buffer);
                            let _ = sink.save_batch(&batch).await;
                        }
                    }
                    _ = flush_ticker.tick() => {
                        if !buffer.is_empty() {
                            let batch = std::mem::take(&mut buffer);
                            let _ = sink.save_batch(&batch).await;
                        }
                    }
                }
            }
        });

        (Self { sender, storage }, handle)
    }

    pub async fn push(&self, payload: IngestPayload) -> Result<()> {
        self.sender.send(payload).await.map_err(|_| {
            homeforge_common::PlatformError::ResourceExhausted("Ingest queue buffer is full".into())
        })
    }

    pub async fn query_recent(&self, limit: usize) -> Result<Vec<IngestPayload>> {
        self.storage.query_records(limit).await
    }
}
