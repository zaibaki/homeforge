use clap::{Parser, Subcommand};
use homeforge_common::{NodeTelemetry, ParserType, ScraperTask, TaskPriority};
use std::process::Command;
use uuid::Uuid;

#[derive(Parser, Debug)]
#[command(name = "homeforge")]
#[command(about = "HomeForge Unified Homelab Infrastructure-as-Code & Swarm CLI")]
#[command(version = "0.1.0")]
struct Cli {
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

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Inspect cluster health and API gateway status
    Health,

    /// Node management and inventory
    Node {
        #[command(subcommand)]
        cmd: NodeCommands,
    },

    /// Scraper task dispatching and queue management
    Task {
        #[command(subcommand)]
        cmd: TaskCommands,
    },

    /// Query and inspect ingested scraped data
    Data {
        #[command(subcommand)]
        cmd: DataCommands,
    },

    /// Secrets encryption and management (SOPS/age integration)
    Secret {
        #[command(subcommand)]
        cmd: SecretCommands,
    },
}

#[derive(Subcommand, Debug)]
enum NodeCommands {
    /// List all active nodes in the cluster with hardware telemetry
    List,
}

#[derive(Subcommand, Debug)]
enum TaskCommands {
    /// Dispatch a new web scraping job to the cluster
    Dispatch {
        #[arg(short, long)]
        url: String,

        #[arg(short, long, default_value = "normal")]
        priority: String,

        #[arg(long, default_value = "70")]
        max_cpu: u8,

        #[arg(long, default_value = "256")]
        max_memory_mb: u32,
    },
}

#[derive(Subcommand, Debug)]
enum DataCommands {
    /// Query recently ingested payloads
    Query {
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },
}

#[derive(Subcommand, Debug)]
enum SecretCommands {
    /// Encrypt a file using SOPS and configured age recipient keys
    Encrypt { file: String },
    /// Decrypt an encrypted SOPS file
    Decrypt { file: String },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let client = reqwest::Client::new();

    match cli.command {
        Commands::Health => {
            println!("🔍 Checking HomeForge API Gateway at {}", cli.api_url);
            let health_url = format!("{}/healthz", cli.api_url);
            match client.get(&health_url).send().await {
                Ok(resp) if resp.status().is_success() => {
                    println!("🟢 API Gateway: ONLINE (Status: 200 OK)");
                }
                Ok(resp) => {
                    println!("🟡 API Gateway: UNHEALTHY (Status: {})", resp.status());
                }
                Err(e) => {
                    println!("🔴 API Gateway: UNREACHABLE ({})", e);
                }
            }
        }

        Commands::Node { cmd } => match cmd {
            NodeCommands::List => {
                let url = format!("{}/api/v1/nodes", cli.api_url);
                match client.get(&url).send().await {
                    Ok(resp) if resp.status().is_success() => {
                        let nodes: Vec<NodeTelemetry> = resp.json().await?;
                        if nodes.is_empty() {
                            println!("ℹ️  No active nodes currently registered.");
                        } else {
                            println!(
                                "{:<20} {:<15} {:<10} {:<12} {:<10} {:<10}",
                                "NODE ID", "ROLE", "CPU LOAD", "MEM FREE", "TEMP", "WORKERS"
                            );
                            println!("{}", "-".repeat(80));
                            for n in nodes {
                                let temp_str = n
                                    .temperature_celsius
                                    .map(|t| format!("{:.1}°C", t))
                                    .unwrap_or_else(|| "N/A".into());
                                println!(
                                    "{:<20} {:<15?} {:<10.2} {:<12} {:<10} {}/{}",
                                    n.node_id,
                                    n.role,
                                    n.cpu_load_avg_1m,
                                    format!("{}MB", n.memory_available_mb),
                                    temp_str,
                                    n.running_workers,
                                    n.max_worker_capacity
                                );
                            }
                        }
                    }
                    Ok(resp) => println!("Error fetching nodes: {}", resp.status()),
                    Err(e) => println!("Failed to reach API: {}", e),
                }
            }
        },

        Commands::Task { cmd } => match cmd {
            TaskCommands::Dispatch {
                url,
                priority,
                max_cpu,
                max_memory_mb,
            } => {
                let prio = match priority.to_lowercase().as_str() {
                    "urgent" => TaskPriority::Urgent,
                    "high" => TaskPriority::High,
                    "low" => TaskPriority::Low,
                    _ => TaskPriority::Normal,
                };

                let task = ScraperTask {
                    task_id: Uuid::new_v4(),
                    target_url: url.clone(),
                    parser_type: ParserType::NativeHttp,
                    priority: prio,
                    max_cpu_percent: max_cpu,
                    max_memory_mb,
                    timeout_seconds: 30,
                    custom_headers: None,
                    created_at: chrono::Utc::now(),
                };

                let endpoint = format!("{}/api/v1/tasks/dispatch", cli.api_url);
                let resp = client.post(&endpoint).json(&task).send().await?;
                if resp.status().is_success() {
                    println!("🚀 Task dispatched successfully!");
                    println!("   Task ID: {}", task.task_id);
                    println!("   Target:  {}", url);
                } else {
                    println!("❌ Failed to dispatch task: HTTP {}", resp.status());
                }
            }
        },

        Commands::Data { cmd } => match cmd {
            DataCommands::Query { limit } => {
                let endpoint = format!("{}/api/v1/data/records?limit={}", cli.api_url, limit);
                let resp = client.get(&endpoint).send().await?;
                if resp.status().is_success() {
                    let records: serde_json::Value = resp.json().await?;
                    println!("{}", serde_json::to_string_pretty(&records)?);
                } else {
                    println!("❌ Query failed: HTTP {}", resp.status());
                }
            }
        },

        Commands::Secret { cmd } => match cmd {
            SecretCommands::Encrypt { file } => {
                println!("🔒 Encrypting {} with SOPS / age...", file);
                let status = Command::new("sops")
                    .args(["--encrypt", "--in-place", &file])
                    .status();
                match status {
                    Ok(s) if s.success() => println!("✓ File successfully encrypted: {}", file),
                    _ => println!("Note: Make sure 'sops' and age keys are configured in ~/.config/sops/age/keys.txt"),
                }
            }
            SecretCommands::Decrypt { file } => {
                println!("🔓 Decrypting {}...", file);
                let status = Command::new("sops")
                    .args(["--decrypt", "--in-place", &file])
                    .status();
                match status {
                    Ok(s) if s.success() => println!("✓ File successfully decrypted: {}", file),
                    _ => println!("Note: Ensure valid SOPS age private key is available."),
                }
            }
        },
    }

    Ok(())
}
