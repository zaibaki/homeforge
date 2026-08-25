# Zero-Trust Security & Hardening Guide

## 1. Zero-Trust Principles for HomeLab

In a homelab that runs web-accessible APIs and distributed web scrapers, security cannot rely on perimeter firewalls alone. An infected scraper process or rogue target payload must never compromise storage or cluster control planes.

```mermaid
flowchart LR
    A["Identity & Auth<br/>(mTLS + Scraper API Keys + OAuth2 JWT)"] --> B["Network Segmentation<br/>(WireGuard Overlay + nftables/UFW)"]
    B --> C["Process Sandboxing<br/>(Linux cgroups v2 + non-root UID + seccomp)"]
    C --> D["Encrypted State<br/>(SOPS + age keys + LUKS at rest)"]
    D --> E["Continuous Auditing<br/>(Vector logs + immutable event trail)"]
```

---

## 2. Secrets Management with SOPS and `age`

We reject storing plaintext credentials in git or hardcoded configs. All sensitive parameters (API tokens, database credentials, TLS private keys) are encrypted using `sops` with `age` encryption.

### Secret Lifecycle:
1. **Key Generation**:
   ```bash
   # Generate an age private key on an isolated admin workstation
   age-keygen -o ~/.config/sops/age/keys.txt
   # Extract the public recipient key
   age-keygen -y ~/.config/sops/age/keys.txt
   # Output: age1ql3z7hjy54pw3hyww5ayyfg7zqgvc7w3j2elw8zmrj2kg5sfn9aqmcac8p
   ```

2. **SOPS Configuration (`.sops.yaml`)**:
   ```yaml
   creation_rules:
     - path_regex: infra/secrets/.*\.enc\.yaml$
       key_groups:
         - age:
             - "age1ql3z7hjy54pw3hyww5ayyfg7zqgvc7w3j2elw8zmrj2kg5sfn9aqmcac8p"
   ```

3. **Encryption & Decryption via CLI**:
   ```bash
   # Edit secrets in-place
   sops infra/secrets/prod.enc.yaml

   # Or via HomeForge CLI:
   homeforge secret encrypt infra/secrets/prod.yaml
   homeforge secret decrypt infra/secrets/prod.enc.yaml
   ```

---

## 3. Mutual TLS (mTLS) & Inter-Node Communication

Node-to-node traffic and scraper-to-gateway telemetry use strict mTLS or WireGuard kernel encryption:
- **Root CA**: Internal offline Root CA generated via `scripts/generate-certs.sh`.
- **Node Certificates**: Ephemeral/rotatable node certificates issued per host identifier.
- **Client Certificate Enforcement**: Traefik and Axum API Gateway verify client certificates for all internal ingress endpoints (`/internal/v1/*`).

---

## 4. Host-Level OS Hardening

All Debian/Ubuntu/Alpine nodes in the cluster must be initialized with the hardening baseline applied by `scripts/bootstrap-node.sh`:
1. **SSH Hardening**:
   - `PasswordAuthentication no`
   - `PermitRootLogin prohibit-password`
   - `MaxAuthTries 3`
   - Custom non-standard SSH port or WireGuard-only SSH listening.
2. **Firewall & Intrusion Defense**:
   - Default deny incoming on `ufw`/`nftables`.
   - `fail2ban` / `CrowdSec` monitoring authentication failure logs with progressive ban timers.
3. **Kernel & Sysctl Parameters**:
   ```ini
   # /etc/sysctl.d/99-homeforge-security.conf
   net.ipv4.conf.all.rp_filter = 1
   net.ipv4.conf.default.rp_filter = 1
   net.ipv4.icmp_echo_ignore_broadcasts = 1
   net.ipv4.conf.all.accept_source_route = 0
   net.ipv4.tcp_syncookies = 1
   fs.protected_hardlinks = 1
   fs.protected_symlinks = 1
   kernel.dmesg_restrict = 1
   ```
