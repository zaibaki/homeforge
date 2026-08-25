mod collector;
mod executor;

use clap::Parser;
use collector::SystemCollector;
use executor::TaskExecutor;
use homeforge_common::{crypto, NodeRole, ScraperTask};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Parser, Debug)]
#[command(name = "homeforge-agent")]
#[command(about = "Lightweight Scraper & Node Telemetry Daemon for Homelab")]
struct Args {
    #[arg(short, long, env = "HF_NODE_ID", default_value = "scraper-node-01")]
    node_id: String,

    #[arg(
        short,
        long,
        env = "HF_API_URL",
        default_value = "http://127.0.0.1:8080"
    )]
    api_url: String,

    #[arg(
        short,
        long,
        env = "HF_CLUSTER_SECRET",
        default_value = "dev-secret-key"
    )]
    secret: String,

    #[arg(short, long, env = "HF_MAX_WORKERS", default_value = "2")]
    max_workers: usize,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    homeforge_common::telemetry::init_telemetry("homeforge-agent");
    let args = Args::parse();

    tracing::info!(
        node_id = %args.node_id,
        api_url = %args.api_url,
        max_workers = %args.max_workers,
        "Starting HomeForge Node Agent"
    );

    let running_workers = Arc::new(AtomicUsize::new(0));
    let shutdown_signal = Arc::new(AtomicBool::new(false));

    let collector = Arc::new(SystemCollector::new(
        args.node_id.clone(),
        NodeRole::LegacyScraper,
        args.max_workers,
    ));

    let executor = Arc::new(TaskExecutor::new(args.node_id.clone()));
    let client = reqwest::Client::new();
    let auth_token = crypto::generate_node_token(&args.node_id, &args.secret);

    // Heartbeat & Telemetry Task
    let collector_clone = collector.clone();
    let workers_clone = running_workers.clone();
    let api_url = args.api_url.clone();
    let token = auth_token.clone();
    let shutdown_clone = shutdown_signal.clone();

    let heartbeat_handle = tokio::spawn(async move {
        while !shutdown_clone.load(Ordering::Relaxed) {
            let active = workers_clone.load(Ordering::Relaxed);
            let telemetry = collector_clone.collect(active);

            // Send telemetry to API Gateway
            let endpoint = format!("{}/api/v1/nodes/heartbeat", api_url);
            let _ = client
                .post(&endpoint)
                .header("X-HomeForge-Node-Token", &token)
                .json(&telemetry)
                .send()
                .await;

            tracing::debug!(
                cpu_load = telemetry.cpu_load_avg_1m,
                mem_avail_mb = telemetry.memory_available_mb,
                "Heartbeat reported"
            );

            sleep(Duration::from_secs(10)).await;
        }
    });

    // Worker Loop: Poll for tasks and execute with backpressure
    let client = reqwest::Client::new();
    let api_url = args.api_url.clone();
    let node_id = args.node_id.clone();
    let shutdown_clone = shutdown_signal.clone();

    let worker_handle = tokio::spawn(async move {
        while !shutdown_clone.load(Ordering::Relaxed) {
            let current = running_workers.load(Ordering::Relaxed);
            if current < args.max_workers {
                // Poll for pending scraper task
                let endpoint = format!("{}/api/v1/tasks/pending?node_id={}", api_url, node_id);
                if let Ok(resp) = client
                    .get(&endpoint)
                    .header("X-HomeForge-Node-Token", &auth_token)
                    .send()
                    .await
                {
                    if resp.status().is_success() {
                        if let Ok(Some(task)) = resp.json::<Option<ScraperTask>>().await {
                            running_workers.fetch_add(1, Ordering::SeqCst);
                            let exec = executor.clone();
                            let workers_ref = running_workers.clone();
                            let api_url_ref = api_url.clone();
                            let token_ref = auth_token.clone();
                            let client_ref = client.clone();

                            tokio::spawn(async move {
                                match exec.execute_task(&task).await {
                                    Ok(payload) => {
                                        let ingest_ep =
                                            format!("{}/api/v1/ingest/records", api_url_ref);
                                        let _ = client_ref
                                            .post(&ingest_ep)
                                            .header("X-HomeForge-Node-Token", &token_ref)
                                            .json(&payload)
                                            .send()
                                            .await;
                                        tracing::info!(task_id = %task.task_id, "Payload ingested successfully");
                                    }
                                    Err(e) => {
                                        tracing::error!(task_id = %task.task_id, error = %e, "Task failed");
                                    }
                                }
                                workers_ref.fetch_sub(1, Ordering::SeqCst);
                            });
                        }
                    }
                }
            }

            sleep(Duration::from_millis(500)).await;
        }
    });

    // Wait for SIGINT / SIGTERM
    tokio::signal::ctrl_c().await?;
    tracing::info!("Shutdown signal received, shutting down gracefully...");
    shutdown_signal.store(true, Ordering::Relaxed);

    let _ = tokio::join!(heartbeat_handle, worker_handle);
    tracing::info!("Agent stopped");
    Ok(())
}
