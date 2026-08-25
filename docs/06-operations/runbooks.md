# Homelab Operational Runbooks

## Runbook 01: Deploying a New Legacy Scraper Node

1. **Hardware Preparation**:
   - Install Debian 12 / Alpine Minimal on the target machine.
   - Configure a static IP in VLAN 40 (e.g., `192.168.40.15`).

2. **Automated Bootstrap**:
   ```bash
   # From admin workstation
   ssh root@192.168.40.15 'bash -s' < scripts/bootstrap-node.sh --role scraper
   ```

3. **Install `homeforge-agent`**:
   ```bash
   # Copy pre-compiled binary & systemd service
   scp target/release/homeforge-agent root@192.168.40.15:/usr/local/bin/
   scp infra/systemd/homeforge-agent.service root@192.168.40.15:/etc/systemd/system/
   
   # Enable and start
   ssh root@192.168.40.15 "systemctl daemon-reload && systemctl enable --now homeforge-agent"
   ```

4. **Verify Health**:
   ```bash
   homeforge node list
   ```

---

## Runbook 02: Rotating API Tokens & Secrets

1. Decrypt production secrets file:
   ```bash
   sops infra/secrets/prod.enc.yaml
   ```
2. Modify the `scraper_auth_token` or `jwt_secret` parameter.
3. Save and encrypt.
4. Reload API Gateway without downtime:
   ```bash
   systemctl reload homeforge-api || docker compose -f infra/docker/compose.core.yml restart api-gateway
   ```

---

## Runbook 03: Handling High Scraper Memory Pressure

If an older node triggers an alert for high load or thermal warnings:
1. View active scraper cgroups on the node:
   ```bash
   systemd-cgtop
   ```
2. Throttle agent concurrency via CLI:
   ```bash
   homeforge node set-concurrency --node-id legacy-01 --max-tasks 1
   ```
3. Restart stuck worker instances gracefully:
   ```bash
   systemctl kill --signal=SIGTERM homeforge-worker@*
   ```
