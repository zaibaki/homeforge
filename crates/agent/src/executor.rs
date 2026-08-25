use homeforge_common::{IngestPayload, ParserType, PlatformError, Result, ScraperTask};
use std::time::Instant;

pub struct TaskExecutor {
    client: reqwest::Client,
    node_id: String,
}

impl TaskExecutor {
    pub fn new(node_id: String) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .user_agent("HomeForge-Scraper-Bot/1.0 (+https://homeforge.local)")
            .build()
            .unwrap_or_default();

        Self { client, node_id }
    }

    /// Execute a task within configured limits
    pub async fn execute_task(&self, task: &ScraperTask) -> Result<IngestPayload> {
        let start = Instant::now();
        tracing::info!(task_id = %task.task_id, target_url = %task.target_url, "Starting task execution");

        match task.parser_type {
            ParserType::NativeHttp | ParserType::ApiStream => {
                let mut req = self.client.get(&task.target_url);
                if let Some(headers) = &task.custom_headers {
                    for (k, v) in headers {
                        req = req.header(k, v);
                    }
                }

                let resp = req.send().await.map_err(|e| {
                    PlatformError::TaskExecution(format!("HTTP request failed: {}", e))
                })?;

                let status = resp.status().as_u16();
                let body_text = resp.text().await.map_err(|e| {
                    PlatformError::TaskExecution(format!("Failed to read body: {}", e))
                })?;

                let duration_ms = start.elapsed().as_millis() as u64;

                // Extract basic content / title / size
                let payload_data = serde_json::json!({
                    "content_length": body_text.len(),
                    "snippet": body_text.chars().take(500).collect::<String>(),
                    "extracted_title": extract_html_title(&body_text),
                });

                Ok(IngestPayload {
                    task_id: task.task_id,
                    source_url: task.target_url.clone(),
                    node_id: self.node_id.clone(),
                    scraped_at: chrono::Utc::now(),
                    status_code: status,
                    execution_duration_ms: duration_ms,
                    payload_type: "html_extraction".into(),
                    data: payload_data,
                    raw_blob_ref: None,
                })
            }
            ParserType::HeadlessBrowser => {
                // Return error if invoked on low-resource legacy node without headless capabilities
                Err(PlatformError::ResourceExhausted(
                    "Headless browser scraping not supported on this low-memory node".into(),
                ))
            }
        }
    }
}

fn extract_html_title(html: &str) -> Option<String> {
    let lower = html.to_lowercase();
    if let Some(start) = lower.find("<title>") {
        if let Some(end) = lower[start..].find("</title>") {
            let title = &html[start + 7..start + end];
            return Some(title.trim().to_string());
        }
    }
    None
}
