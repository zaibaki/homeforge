# HomeForge Platform Architecture Overview

## 1. System Context & Purpose

**HomeForge** is a production-ready, security-first Infrastructure-as-Code (IaC) and automation platform designed to turn heterogeneous homelab hardware into a reliable, self-healing computing environment.

The platform solves three core operational goals:
1. **Core Workload & API Hosting**: Hosting persistent server databases, storage clusters, and an authenticated, public/private REST and gRPC API layer.
2. **Distributed Scraper Farm on Legacy Hardware**: Reclaiming older x86_64 / ARM compute units to execute distributed web scraping, extraction, and batch jobs without overwhelming memory or CPU limits.
3. **High-Throughput Ingestion Pipeline**: Streaming, validating, and persisting scraped records into structured storage (PostgreSQL / ClickHouse / MinIO) with backpressure management.

---

## 2. Component Topology

```mermaid
flowchart TB
    subgraph Edge ["1. Ingress & Edge Tier"]
        Internet(("Public Internet"))
        Traefik["Traefik / Caddy Reverse Proxy<br/>(TLS Termination, Rate Limiting, WAF)"]
        CrowdSec["CrowdSec Bouncer (IP Reputation & Intrusion Defense)"]
        Internet -->|HTTPS :443| Traefik
        CrowdSec -.-> Traefik
    end

    subgraph Core ["2. Core Server Tier (Primary Control Plane)"]
        APIGateway["HomeForge API Gateway<br/>(Axum, JWT/API Key Auth, Tower Middleware)"]
        IngestEngine["HomeForge Ingestion Engine<br/>(Tokio async channels, batch flusher)"]
        TaskBroker["NATS JetStream Message Broker<br/>(Distributed Queues & Work Delivery)"]
        Postgres[("PostgreSQL Cluster<br/>(Metadata, Auth, Scrape Schedules)")]
        ClickHouse[("ClickHouse / Timescale<br/>(High-Volume Scraped Payloads)")]
        MinIO[("MinIO S3 Compatible Object Storage<br/>(Raw HTML/PDF/Binary Artifacts)")]
        
        Traefik -->|Internal mTLS| APIGateway
        APIGateway --> IngestEngine
        APIGateway --> TaskBroker
        IngestEngine --> Postgres
        IngestEngine --> ClickHouse
        IngestEngine --> MinIO
    end

    subgraph Scrapers ["3. Legacy Scraper Farm (Heterogeneous Nodes)"]
        Node1["Legacy Node Alpha (e.g. Core 2 Quad / 4GB RAM)"]
        Node2["Legacy Node Beta (e.g. 4th Gen i3 / 8GB RAM)"]
        NodeN["Legacy Node Gamma (e.g. Raspberry Pi 4 / Celeron)"]
        
        Agent1["homeforge-agent (Rust daemon, <15MB RSS)"]
        Agent2["homeforge-agent (Rust daemon, <15MB RSS)"]
        AgentN["homeforge-agent (Rust daemon, <15MB RSS)"]
        
        Worker1["Sandboxed Worker (cgroups: CPU max 70%, RAM 512MB)"]
        Worker2["Sandboxed Worker (cgroups: CPU max 70%, RAM 512MB)"]
        
        Node1 --- Agent1 --> Worker1
        Node2 --- Agent2 --> Worker2
        NodeN --- AgentN
        
        TaskBroker -.->|Pull Tasks over WireGuard VPN| Agent1
        TaskBroker -.->|Pull Tasks over WireGuard VPN| Agent2
        TaskBroker -.->|Pull Tasks over WireGuard VPN| AgentN
        
        Worker1 -->|Submit Data via Token Auth| APIGateway
        Worker2 -->|Submit Data via Token Auth| APIGateway
    end

    subgraph Ops ["4. Observability & Management Tier"]
        Prometheus["Prometheus / VictoriaMetrics"]
        Grafana["Grafana Dashboards"]
        Vector["Vector Log Forwarder"]
        CLI["homeforge CLI (Admin Orchestrator)"]
        
        Agent1 -.->|Telemetry :9100| Prometheus
        APIGateway -.->|Metrics :9090| Prometheus
        Prometheus --> Grafana
        CLI -.-> APIGateway
    end
```

---

## 3. Hardware & Network Tiering

| Tier | Target Hardware | OS & Runtime | Role | Security Profile |
| :--- | :--- | :--- | :--- | :--- |
| **Tier 1: Core Controller & DB** | Multi-core x86_64, NVMe/ZFS SSDs, 16GB+ ECC/Non-ECC RAM | Debian 12 / Ubuntu Server / Proxmox | API Gateway, Ingestion Engine, Databases, Message Broker, S3 | Private subnet, mTLS, ZFS snapshot replication, no direct public SSH |
| **Tier 2: Legacy Scraper Nodes** | Older dual/quad-core CPUs (e.g. Sandy Bridge, Core 2, Celeron, Pi4), 2-8GB RAM | Minimal Debian / Alpine Linux | `homeforge-agent`, Headless scraping tasks, rotating proxies | WireGuard mesh only, strict cgroups limits, ro root filesystem option |
| **Tier 3: Ingress / DMZ** | Edge router / Mini PC / Cloudflare Tunnel | Alpine Linux / Container | Traefik reverse proxy, CrowdSec, Let's Encrypt TLS renewal | Zero private key access to DBs; proxying only |

---

## 4. Key Architectural Decision Records (ADRs)

- **ADR-001: Rust for Platform Binaries**: Chosen for memory safety, near-zero idle resource consumption on legacy hardware (<15MB RSS), deterministic performance without GC pauses, and single self-contained binary distributions.
- **ADR-002: SOPS + Age for Secret Management**: Secrets are encrypted per-file in git with public keys. Decryption requires private age keys loaded via environment or systemd credentials, preventing accidental leaks.
- **ADR-003: NATS JetStream for Task Queues**: Chosen over Kafka (too heavy for homelab) and Celery/RabbitMQ for its single lightweight binary, ultra-low CPU footprint, persistent streams, and pull-based consumer scaling.
- **ADR-004: WireGuard Mesh Networking**: All node-to-node communication traverses an encrypted WireGuard VPN overlay, eliminating exposed ports on home router firewalls.
