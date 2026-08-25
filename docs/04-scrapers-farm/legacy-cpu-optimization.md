# Legacy CPU Optimization & Scraper Swarm Guide

## 1. Challenge with Older Hardware

Running modern automation and scrapers on older CPUs (Core 2 Duo/Quad, early i3/i5, Atom, Celeron, or 1GB-4GB RAM boxes) introduces specific hazards:
- High thermal spikes under continuous high CPU loads.
- Severe thrashing when memory runs out and Linux swaps to slow mechanical HDDs.
- Browser-based scrapers (Headless Chrome/Puppeteer/Playwright) consuming 500MB+ per tab.

---

## 2. Optimization Principles

```mermaid
graph TD
    A["Lightweight Rust Node Agent (<15MB RSS)"] --> B["Strict cgroups v2 Limits (CPU Quota & RAM Hard Limit)"]
    B --> C["Lightweight Engine (Native HTTP/HTML Parsers vs Headless Browser)"]
    C --> D["Dynamic Backpressure & Thermal Throttling"]
    D --> E["Work Queue Pull Pattern (Pulls only when capacity is free)"]
```

### 1. Zero-Garbage-Collection Daemon
`homeforge-agent` is written in Rust. It runs as a native single binary with zero runtime overhead (no JVM, no Python GIL, no NodeJS event loop bloat), idling at <15MB RAM and ~0.1% CPU.

### 2. cgroups v2 Sandboxing
Every scraper worker spawned by the agent is placed in an isolated cgroup slice:
```ini
# /etc/systemd/system/homeforge-worker@.service
[Unit]
Description=HomeForge Scraper Sandbox Worker %i
After=network.target

[Service]
Type=simple
User=homeforge-worker
Group=homeforge-worker
ExecStart=/usr/local/bin/homeforge-worker --task-id %i
CPUQuota=75%
MemoryMax=512M
MemoryHigh=400M
MemorySwapMax=0
Nice=10
```
> Setting `MemorySwapMax=0` prevents the legacy system from locking up during memory pressure, triggering immediate OOM worker recovery instead of whole-system disk thrashing.

### 3. Backpressure & Thermal Self-Regulation
The agent continuously samples `/proc/loadavg` and `/sys/class/thermal/thermal_zone*/temp`. If CPU load exceeds `(NumCores * 0.85)` or temperature exceeds `75°C`:
- The agent stops pulling new tasks from NATS JetStream.
- Running workers are throttled or yielded.
- Once metrics cool down, task consumption automatically resumes.

### 4. Direct HTTP Streaming vs Heavy Browsers
For 85% of scraping tasks, lightweight native HTTP engines (`reqwest` with `scraper` / `lol-html` in Rust or lightweight Python `requests` + `selectolax`) are preferred over Chromium, yielding a 10x-50x reduction in RAM and CPU usage per job.
