# ⚡ HomeForge — Homelab Infrastructure-as-Code & Swarm Platform

> Production-grade, Zero-Trust Infrastructure-as-Code platform and distributed scraping swarm engineered for heterogeneous homelab environments.

[![Rust CI](https://github.com/zaibaki/infra_as_code_home/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/zaibaki/infra_as_code_home/actions/workflows/rust-ci.yml)
[![License](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)

---

## 🌟 Key Capabilities

- **🦀 High-Performance Native Rust Stack**:
  - `homeforge-cli`: Admin control plane and cluster management CLI.
  - `homeforge-agent`: Ultra-lightweight daemon (<15MB RAM idle) with procfs telemetry and backpressure awareness.
  - `homeforge-api`: Async web API with Axum, mTLS authentication, rate limiting, and metrics.
  - `homeforge-ingest`: Stream ingestion pipeline with asynchronous batching and storage sinks.
- **🛡️ Zero-Trust Security**:
  - Encrypted git state via `SOPS` and `age` keys.
  - Inter-node mTLS authentication and WireGuard mesh overlay.
  - Defense-in-depth with systemd sandboxing, cgroups v2 resource ceilings, and non-root services.
- **🖥️ Legacy Hardware Optimization**:
  - Designed to run safely on older CPUs (Core 2 Quad, Sandy Bridge, Atom, Celeron, Pi4) without runaway swapping or thermal overheating.
- **📚 Deep Documentation**:
  - Dedicated architecture, security, network, operations, and developer runbooks in [`docs/`](docs/).

---

## 📁 Repository Structure

```
infra_as_code_home/
├── crates/                       # Rust Workspace Crates
│   ├── common/                   # Shared types, models, crypto & telemetry
│   ├── agent/                    # Node daemon & worker runner for legacy CPUs
│   ├── api-gateway/              # Web-accessible REST & ingestion API gateway
│   ├── ingest-engine/            # High-throughput data ingestion pipeline
│   └── cli/                      # Unified `homeforge` operator CLI
├── docs/                         # Specialized Documentation Suite
│   ├── 01-architecture/          # System topology & ADRs
│   ├── 02-security/              # Zero-trust guide, mTLS, SOPS & age
│   ├── 03-infrastructure/        # Provisioning & network architecture
│   ├── 04-scrapers-farm/         # Legacy CPU optimization & task queue
│   ├── 05-api-and-ingestion/     # API endpoints & ingestion flow
│   ├── 06-operations/            # Runbooks & disaster recovery
│   └── 07-development/           # Local development & test harness
├── infra/                        # Infrastructure Declarations
│   ├── docker/                   # Docker compose stacks (core, observability)
│   ├── terraform/                # Bare-metal & cloud provisioning modules
│   ├── ansible/                  # OS hardening & deployment playbooks
│   └── systemd/                  # Hardened systemd service unit templates
├── scripts/                      # Bash Bootstrapping & Operational Scripts
│   ├── setup-toolchain.sh        # Developer workstation toolchain installer
│   ├── bootstrap-node.sh         # Bare-metal host OS hardening script
│   ├── generate-certs.sh         # Internal PKI & mTLS cert generator
│   └── backup-restore.sh         # Automated snapshots & disaster recovery
├── Makefile                      # Standardized automation entrypoint
└── Cargo.toml                    # Root workspace manifest
```

---

## 🚀 Quickstart

### 1. Developer Setup
```bash
# Set up toolchain (Rust, cargo, clippy, age)
make setup

# Generate internal PKI & mTLS certificates
make certs
```

### 2. Run Tests & Validation
```bash
# Run Rust workspace unit and integration tests
make test

# Run Clippy linter
make clippy

# Validate shell script syntax
make lint-scripts
```

### 3. Start Local Development Environment
```bash
# Launch Docker infrastructure (PostgreSQL, NATS JetStream, MinIO, Traefik)
make stack-up

# In terminal 1: Run API Gateway
cargo run -p homeforge-api

# In terminal 2: Run Scraper Agent
cargo run -p homeforge-agent

# In terminal 3: Query status via CLI
cargo run -p homeforge-cli -- health
cargo run -p homeforge-cli -- node list
cargo run -p homeforge-cli -- task dispatch --url "https://news.ycombinator.com"
```

---

## 📖 Detailed Documentation

- [01 - Architecture & Topology](docs/01-architecture/overview.md)
- [02 - Zero-Trust Security Guide](docs/02-security/zero-trust-guide.md)
- [03 - Infrastructure Provisioning](docs/03-infrastructure/provisioning-guide.md)
- [04 - Legacy Scraper Swarm](docs/04-scrapers-farm/legacy-cpu-optimization.md)
- [05 - API & Ingestion Engine Spec](docs/05-api-and-ingestion/api-spec.md)
- [06 - Operations Runbooks](docs/06-operations/runbooks.md) & [Disaster Recovery](docs/06-operations/disaster-recovery.md)
- [07 - Local Development Guide](docs/07-development/local-setup.md)
