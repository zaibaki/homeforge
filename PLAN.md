# Implementation Plan: Production-Grade Homelab Infrastructure-as-Code Platform ("HomeForge")

## Goal Description
Design and build a modular, production-grade Infrastructure-as-Code (IaC) and automation platform for a home lab environment. The architecture is engineered to run high-throughput server workloads, an ingestion pipeline, and an external-facing secure API, while orchestrating distributed scrapers across heterogeneous hardware (including legacy/older CPUs). 

The platform prioritizes **Zero-Trust Security**, **declarative reproducibility**, **deep documentation**, and uses **Rust** for custom control-plane CLI tools, worker node daemons, and the high-performance API ingestion engine, paired with **Bash** and existing proven IaC engines (OpenTofu/Terraform, Ansible, Cloud-init, Container/K3s orchestration) for host bootstrap and provisioning.

---

## User Review Required

> [!IMPORTANT]
> **Key Architecture Decisions for Approval:**
> 1. **Rust Monorepo Layout**: The repository will contain a unified Rust workspace (`crates/cli`, `crates/agent`, `crates/api-gateway`, `crates/ingest-engine`, `crates/common`) alongside declarative infrastructure declarations (`infra/terraform`, `infra/ansible`, `infra/k8s-nomad`, `infra/docker-compose`).
> 2. **Hardware Segmentation**: Older CPU nodes will run lightweight Rust scraper agents (`homeforge-agent`) with explicit cgroups/Linux namespace resource caps (CPU quota, memory limits) and isolated network routing to ensure stability and isolation from core database/storage tiers.
> 3. **Security & Secrets**: Secrets will be managed via `SOPS + age` for declarative git storage, backed by WireGuard/mTLS mesh networking, CrowdSec/Fail2ban WAF protection, and an authentication layer (OAuth2/OIDC / API keys) for the public-facing API.
> 4. **Toolchain Installation**: The initial phase will include a bootstrap script (`scripts/setup-toolchain.sh`) to install Rust toolchain (`rustup`, `cargo`, `clippy`), `sops`, `age`, and verify `terraform`/`docker` dependencies.

---

## Architecture Overview

```mermaid
graph TD
    subgraph "External World"
        InternetUsers["Web Clients / Consumers"]
        ExtTargets["Target Websites for Scraping"]
    end

    subgraph "DMZ & Edge Ingress"
        CF["Cloudflare / Reverse Proxy (Traefik/Caddy)"]
        WAF["WAF & CrowdSec / Rate Limiting"]
        CF --> WAF
    end

    subgraph "Core Server Tier (Modern Hardware / Control Plane)"
        APIGW["Rust API Gateway (Axum / Tower / mTLS)"]
        IngestEngine["Rust Ingestion Engine (Tokio / NATS / Channels)"]
        StateDB[("PostgreSQL / ClickHouse / Timescale")]
        BlobStore[("MinIO S3 Object Storage")]
        TaskQueue["Task & Job Dispatcher (NATS JetStream)"]
        Observability["Prometheus + Grafana + Vector Logging"]
        
        WAF --> APIGW
        APIGW --> IngestEngine
        IngestEngine --> StateDB
        IngestEngine --> BlobStore
        APIGW --> TaskQueue
    end

    subgraph "Legacy CPU Scraper Farm (Distributed Nodes)"
        Agent1["Node Agent 1 (Rust Daemon)"]
        Agent2["Node Agent 2 (Rust Daemon)"]
        AgentN["Node Agent N (Rust Daemon)"]
        
        Worker1["Scraper Worker Sandbox (cgroups/RAM capped)"]
        Worker2["Scraper Worker Sandbox (cgroups/RAM capped)"]
        
        TaskQueue -.->|Pull scraping jobs| Agent1
        TaskQueue -.->|Pull scraping jobs| Agent2
        TaskQueue -.->|Pull scraping jobs| AgentN
        
        Agent1 --> Worker1
        Agent2 --> Worker2
        
        Worker1 -.->|Scraped payloads via mTLS / Token| APIGW
        Worker2 -.->|Scraped payloads via mTLS / Token| APIGW
        Worker1 --> ExtTargets
        Worker2 --> ExtTargets
    end

    subgraph "Management & IaC Engine"
        CLI["HomeForge CLI (Rust `iac-cli`)"]
        SOPS["SOPS + Age Encrypted Vault"]
        Terraform["OpenTofu / Terraform / Ansible / Cloud-Init"]
        
        CLI --> Terraform
        CLI --> SOPS
    end
```

---

## Proposed Project Structure

```
infra_as_code_home/
├── .github/                      # CI/CD workflows, linting, security scanning
│   └── workflows/
│       ├── rust-ci.yml           # Cargo check, test, clippy, audit
│       ├── terraform-lint.yml    # Tofu/Terraform validate & fmt
│       └── security-scan.yml     # Gitleaks, Trivy, cargo-audit
├── Cargo.toml                    # Rust workspace manifest
├── Cargo.lock
├── Makefile                      # Standardized automation entrypoint
├── README.md                     # Project overview, quickstart & navigation
├── docs/                         # Comprehensive Long-Running Documentation
│   ├── 01-architecture/          # System topology, threat model, decision records (ADRs)
│   ├── 02-security/              # Zero-trust model, mTLS, secret management (SOPS/age), network isolation
│   ├── 03-infrastructure/        # Provisioning guides, OS hardening, hypervisor/bare-metal setup
│   ├── 04-scrapers-farm/         # Legacy CPU optimization, memory limits, task distribution, throttling
│   ├── 05-api-and-ingestion/     # API gateway spec, schemas, ingestion pipelines, authentication
│   ├── 06-operations/            # Runbooks, monitoring, metrics, disaster recovery & backup policies
│   └── 07-development/           # Local dev environment, test harnesses, contributing guide
├── crates/                       # Core Rust Codebase
│   ├── common/                   # Shared protocols, telemetry, crypto, configuration models
│   ├── cli/                      # `homeforge` CLI for orchestration, cluster health, node bootstrap
│   ├── agent/                    # Lightweight node daemon for legacy CPUs & server hosts
│   ├── api-gateway/              # Production web-facing REST/gRPC API with JWT/mTLS auth & rate limits
│   └── ingest-engine/            # High-throughput data ingestion, validation & storage dispatcher
├── infra/                        # Infrastructure Definitions
│   ├── terraform/                # Bare-metal / Proxmox / Cloud modules & environments
│   │   ├── environments/         # prod, staging, homelab-core, scraper-pool
│   │   └── modules/              # compute, networking, security, storage
│   ├── ansible/                  # Host configuration playbooks & OS hardening roles
│   │   ├── playbooks/            # bootstrap.yml, harden.yml, wireguard.yml, node-agent.yml
│   │   └── roles/                # security, docker, rust-agent, zfs
│   ├── docker/                   # Container definitions & compose setups
│   │   ├── compose.core.yml      # Databases, NATS, MinIO, Traefik
│   │   ├── compose.observability.yml # Prometheus, Grafana, Loki, Vector
│   │   └── Dockerfile.*          # Multi-stage optimized Rust container builds
│   └── security/                 # SOPS configuration, age keys, AppArmor/seccomp profiles
├── scripts/                      # Bash Automation & Bootstrapping Utilities
│   ├── setup-toolchain.sh        # Developer machine setup (Rust, SOPS, age, terraform)
│   ├── bootstrap-node.sh         # Bare-metal / OS initialization script with hardening
│   ├── generate-certs.sh         # mTLS & internal PKI certificates generator
│   └── backup-restore.sh         # Automated database & state backup via Restic/ZFS
└── tests/                        # Integration and end-to-end test suites
```

---

## Step-by-Step Implementation Phases

### Phase 1: Git Foundation, Workspace & Toolchain Bootstrap
- Initialize git repository with strict `.gitignore`, `.editorconfig`, and pre-commit hooks.
- Create automated developer and node bootstrap scripts in `scripts/`:
  - `scripts/setup-toolchain.sh`: Installs `rustup` (with `clippy`, `rustfmt`), `sops`, `age`, and checks dependencies.
  - `scripts/bootstrap-node.sh`: Hardens Debian/Ubuntu/Alpine nodes (SSH key only, fail2ban/ufw, sysctl security tuning, disable swap or tune swappiness for older CPUs).
- Configure root `Makefile` with clean developer commands (`make test`, `make lint`, `make build`, `make docs-serve`).

### Phase 2: Specialized Documentation Suite (`docs/`)
Create comprehensive, production-grade documentation spanning 7 domains:
1. `docs/01-architecture/overview.md`: Complete topology, system context, component diagrams, and hardware tiering.
2. `docs/02-security/zero-trust-guide.md`: Secret lifecycle (SOPS/age), network isolation, TLS/mTLS setup, defense-in-depth.
3. `docs/03-infrastructure/provisioning-guide.md`: Bare-metal OS installation, network VLANs/Wireguard mesh, storage topology.
4. `docs/04-scrapers-farm/legacy-cpu-optimization.md`: Low-overhead runtime design, cgroup CPU/memory throttling, avoid swapping, backpressure management.
5. `docs/05-api-and-ingestion/api-spec.md`: OpenAPI specifications, authentication tiers (public vs scraper agent), ingestion throughput benchmarks.
6. `docs/06-operations/runbooks.md` & `disaster-recovery.md`: Emergency procedures, backup policies (3-2-1 strategy), health checks.
7. `docs/07-development/local-setup.md`: Step-by-step local mock cluster setup with Docker Compose.

### Phase 3: Rust Workspace & Common Core (`crates/common`)
- Initialize Cargo workspace with Rust 2021/2024 edition.
- Implement `crates/common`:
  - Configuration management (JSON/YAML/TOML parsing with environment variable overrides using `config` or `serde`).
  - Standardized error handling (`thiserror`, `anyhow`).
  - Structured logging and OpenTelemetry tracing (`tracing`, `tracing-subscriber`).
  - Security utilities (token generation, hashing, payload signature verification).
  - Common models for scraper tasks, node telemetry, health metrics, and ingested records.

### Phase 4: Lightweight Node Agent for Legacy CPUs (`crates/agent`)
- Build a memory-efficient, low-CPU agent daemon tailored for older processors:
  - Small memory footprint (< 15MB RSS), single-binary deployment.
  - Periodic heartbeat reporting CPU load, thermal status, memory headroom, and task capacity.
  - Task puller/worker supervisor (launches sandboxed scraping processes with CPU/memory limits, catches exits, handles timeouts).
  - Backpressure awareness: Pauses or yields compute when system load exceeds threshold.

### Phase 5: High-Performance API Gateway & Ingestion Engine (`crates/api-gateway` & `crates/ingest-engine`)
- Implement `crates/api-gateway`:
  - Built with `axum`, `tokio`, `tower-http`.
  - Secure authentication middleware: API Key headers for scrapers, JWT/OAuth2 bearer tokens for web clients.
  - Strict rate limiting, CORS, security headers (HSTS, CSP, X-Frame-Options), and request size limits.
  - Health probe endpoints (`/healthz`, `/readyz`, `/metrics` for Prometheus).
- Implement `crates/ingest-engine`:
  - Async stream ingestion channel with buffering and batch flushing.
  - Schema validation for incoming scraped payloads.
  - Pluggable storage sink (PostgreSQL / ClickHouse / TimescaleDB / MinIO S3 / filesystem fallback).
  - Integration with message broker / task queue (NATS JetStream).

### Phase 6: Orchestration CLI Tool (`crates/cli`)
- Implement `homeforge` CLI:
  - `homeforge node list / health`: Query and display status of all homelab servers and scraper nodes.
  - `homeforge secret encrypt / decrypt`: Automated wrapper for SOPS + age encryption of config files.
  - `homeforge plan / apply`: Validate infrastructure state, trigger configuration convergence.
  - `homeforge task dispatch`: Submit scraping tasks or ingestion jobs to the queue.

### Phase 7: Infrastructure Declarations & Compose / Ansible Stacks (`infra/`)
- Declarative `docker-compose` stacks for core platform services (PostgreSQL, MinIO, NATS, Traefik, Prometheus, Grafana).
- Ansible playbooks for automated host provisioning, Wireguard VPN mesh configuration, and systemd service installation for `homeforge-agent` and `homeforge-api`.
- Security hardening configs (sysctl, ufw/nftables, logrotate, fail2ban).

---

## Verification Plan

### Automated Tests
1. **Rust Test Suite**:
   ```bash
   cargo check --workspace --all-targets
   cargo test --workspace --all-targets
   cargo clippy --workspace --all-targets -- -D warnings
   ```
2. **Security & Lint Verification**:
   ```bash
   cargo fmt --check
   # Validate config and schema parsing tests
   cargo test -p homeforge-common -p homeforge-api -p homeforge-agent
   ```
3. **Script Verification**:
   ```bash
   bash -n scripts/*.sh   # Syntax checking for all bash scripts
   ```

### Manual Verification
1. **Toolchain bootstrap test**: Run `scripts/setup-toolchain.sh` in dry-run/install mode.
2. **Local Mock Environment**: Spin up local core stack with `docker compose -f infra/docker/compose.core.yml up -d` and verify API gateway endpoints and agent heartbeat registration.
3. **End-to-End Ingestion Flow**: Dispatch a sample scraper task via `homeforge` CLI, observe agent execution on constrained compute, verify data ingestion at the API gateway and persistent storage in DB.
