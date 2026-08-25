# Infrastructure Provisioning & Network Guide

## 1. Provisioning Philosophy

All infrastructure is provisioned through declarative code that can reconstruct the entire home lab from scratch in the event of hardware failure:
1. **Base OS Bootstrap**: Cloud-init / Preseed / Debian Minimal automated via `scripts/bootstrap-node.sh`.
2. **Configuration & Services**: Ansible roles in `infra/ansible/` or Docker Compose declarations in `infra/docker/`.
3. **Platform Controller & Agent Services**: Native Rust systemd daemons managed via `homeforge` CLI.

---

## 2. Network Layout & VLAN Architecture

```
[ Router / Firewall ] (e.g. pfSense / OPNsense / OpenWrt / UniFi)
        │
        ├── VLAN 10 (Management / IPMI / Proxmox GUI) - 192.168.10.0/24 (Strict Admin Only)
        ├── VLAN 20 (Core Servers & Storage Tier)      - 192.168.20.0/24 (Postgres, MinIO, NATS)
        ├── VLAN 30 (DMZ / Web Ingress)              - 192.168.30.0/24 (Traefik, API Gateway)
        ├── VLAN 40 (Legacy Scraper Pool)            - 192.168.40.0/24 (Isolated outbound internet only)
        └── VLAN 50 (WireGuard Mesh Overlay)         - 10.100.0.0/24 (Encrypted cross-node tunnel)
```

### Key Network Isolation Rules:
- **VLAN 40 (Scraper Pool)** CANNOT initiate connections to VLAN 10 or VLAN 20.
- **VLAN 40 (Scraper Pool)** communicates only with the API Gateway on VLAN 30 via port 8443 (mTLS) or WireGuard IP `10.100.0.1`.
- **VLAN 30 (DMZ)** cannot access management ports on other VLANs.

---

## 3. Storage Architecture (ZFS & MinIO Object Store)

### Local Tier:
- **ZFS Mirror Pools**: Used on Tier 1 server for database state, transaction logs, and persistent message queues.
- **Automated Snapshots**: Hourly ZFS snapshots with 7-day local retention.

### Object Storage Tier:
- **MinIO Distributed / Single-Drive S3**:
  - Bucket `homeforge-raw-scrapes`: Immutable storage for raw HTML snapshots, screenshots, and response headers.
  - Bucket `homeforge-backups`: Encrypted offsite target for database dumps.
