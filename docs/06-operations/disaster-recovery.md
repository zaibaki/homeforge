# Disaster Recovery & Backup Strategy

## 1. 3-2-1 Backup Strategy for Homelab

To achieve production-grade resilience, HomeForge adheres to the 3-2-1 backup principle:
- **3 Copies of Data**: Primary Live Storage, Local Encrypted Snapshot (ZFS/Restic), Offsite Cloud Copy (Backblaze B2 / AWS S3 / Secondary remote NAS).
- **2 Different Media**: Local NVMe/SSD mirror and offsite object storage.
- **1 Offsite Copy**: Encrypted with an isolated age key stored only in cold backup.

---

## 2. Automated Backup Execution

Backups run via the automated script `scripts/backup-restore.sh` scheduled via cron / systemd timer:

```bash
# Execute full database and configuration backup
bash scripts/backup-restore.sh --mode backup --target all
```

### Components Backed Up:
1. **PostgreSQL / Relational Data**: Dumped with `pg_dumpall` -> compressed -> encrypted with `age`.
2. **MinIO Object Store**: Synced incrementally to remote bucket using `rclone` or S3 mirror.
3. **SOPS Keys & Cluster Config**: Encrypted offline archive.

---

## 3. Disaster Recovery Drill (Full Restore)

In the event of total server hardware failure:
1. Provision a fresh OS on new hardware.
2. Run toolchain bootstrap:
   ```bash
   git clone <repo_url> /opt/homeforge
   cd /opt/homeforge
   bash scripts/setup-toolchain.sh
   ```
3. Restore secrets from master age key:
   ```bash
   export SOPS_AGE_KEY="<MASTER_RECOVERY_KEY>"
   ```
4. Restore databases & storage state:
   ```bash
   bash scripts/backup-restore.sh --mode restore --backup-file /path/to/backup.tar.gz.age
   ```
5. Launch core services:
   ```bash
   make stack-up
   ```
