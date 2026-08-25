# Local Development & Contributing Guide

## 1. Prerequisites

To develop on HomeForge locally, you will need:
- Linux (x86_64 or aarch64)
- Rust 1.78+ (via `rustup`)
- Docker & Docker Compose
- `git`, `make`, `bash`, `curl`

---

## 2. Fast-Start Environment Setup

1. **Bootstrap Developer Environment**:
   ```bash
   bash scripts/setup-toolchain.sh
   ```

2. **Generate Development Certificates**:
   ```bash
   make certs
   ```

3. **Start Local Infrastructure Dependencies**:
   ```bash
   make stack-up
   ```
   This spins up:
   - PostgreSQL on `localhost:5432`
   - NATS JetStream on `localhost:4222`
   - MinIO Object Storage on `localhost:9000` (Console at `localhost:9001`)
   - Traefik Edge Router on `localhost:80` / `443`

4. **Build and Run All Crates**:
   ```bash
   # Run all unit and integration tests
   make test

   # Run API Gateway locally
   cargo run -p homeforge-api

   # In a separate terminal, run Agent daemon locally
   cargo run -p homeforge-agent -- --config infra/config/agent.dev.toml

   # In a third terminal, interact via CLI
   cargo run -p homeforge-cli -- node list
   ```

---

## 3. Testing and Code Standards

- **Formatting**: Always format with `make fmt`.
- **Linting**: Ensure zero warnings with `make clippy`.
- **Shell Scripts**: Verify syntax with `make lint-scripts`.
