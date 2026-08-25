# Web API Platform & Ingestion Engine Specification

## 1. Overview

The HomeForge API Platform provides a high-throughput, secure entry point for external web clients and distributed scraper workers.

- **Framework**: `axum` with `tokio` multi-threaded async runtime.
- **Middleware**: `tower-http` (Trace, CORS, Compression, RateLimiter, Timeout, Security Headers).
- **Authentication**:
  - **Public Web API**: Bearer JWT / OAuth2 or scoped API Keys.
  - **Internal / Scraper Ingestion**: Dedicated mTLS client certificates or secure HMAC token headers (`X-HomeForge-Node-Token`).

---

## 2. API Endpoints

### System & Health Endpoints
- `GET /healthz` - Liveness check (HTTP 200 OK)
- `GET /readyz` - Readiness check (verifies DB, NATS, storage connections)
- `GET /metrics` - Prometheus formatted metrics (request counts, latency histograms, queue depth)

### Ingestion Endpoints (Scraper Worker Ingress)
- `POST /api/v1/ingest/records`
  - Headers: `X-HomeForge-Node-Token: <token>`, `Content-Type: application/json`
  - Payload:
    ```json
    {
      "task_id": "job-98432-a",
      "source_url": "https://example.com/target",
      "scraped_at": "2026-08-26T00:00:00Z",
      "node_id": "legacy-scraper-01",
      "payload_type": "json",
      "data": {
        "title": "Sample Extracted Content",
        "price": 149.99,
        "raw_hash": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
      }
    }
    ```
  - Response: `202 Accepted` with `{ "status": "queued", "batch_id": "batch-1029" }`

### Scraper Task Management
- `POST /api/v1/tasks/dispatch` - Admin endpoint to enqueue a new scraping job.
- `GET /api/v1/tasks/pending` - Scraper agent polling or JetStream pull trigger.
- `POST /api/v1/tasks/{id}/heartbeat` - Worker heartbeat reporting progress.

### Query & Extraction Endpoints
- `GET /api/v1/data/records?source=...&limit=50` - Web client query for structured data.
- `GET /api/v1/nodes` - Homelab node inventory and real-time health telemetry.

---

## 3. Ingestion Engine Architecture

```mermaid
sequenceDiagram
    participant Worker as Scraper Worker
    participant Gateway as API Gateway (Axum)
    participant Buffer as Async Tokio Channel (MPSC)
    participant Engine as Ingest Engine Flusher
    participant Storage as DB (Postgres / ClickHouse)
    participant S3 as MinIO Blob Store

    Worker->>Gateway: POST /api/v1/ingest/records
    Gateway->>Gateway: Validate Token & Schema
    Gateway->>Buffer: Push to In-Memory Ring Buffer
    Gateway-->>Worker: 202 Accepted (Latency < 2ms)
    
    loop Every 500ms or 1000 items
        Engine->>Buffer: Drain Batch
        Engine->>Storage: Bulk INSERT / Copy
        opt Large Blobs / Raw HTML
            Engine->>S3: Upload raw objects
        end
    end
```
