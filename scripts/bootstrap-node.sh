#!/usr/bin/env bash
# HomeForge Node Hardening & Bootstrap Script
# Usage: sudo bash scripts/bootstrap-node.sh [--role server|scraper]
set -euo pipefail

ROLE="${1:-scraper}"
ROLE="${ROLE#--role=}"
if [ "$ROLE" = "--role" ]; then
  ROLE="${2:-scraper}"
fi

GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

if [ "$(id -u)" -ne 0 ]; then
  echo -e "${RED}Error: This script must be run as root.${NC}"
  exit 1
fi

echo -e "${BLUE}=== Bootstrapping Node for HomeForge (Role: $ROLE) ===${NC}"

# 1. Update and install base security packages
echo -e "${BLUE}[1/5] Installing base security packages...${NC}"
export DEBIAN_FRONTEND=noninteractive
apt-get update -y
apt-get install -y --no-install-recommends \
  curl \
  wget \
  ufw \
  fail2ban \
  ca-certificates \
  htop \
  jq \
  systemd-container

# 2. Kernel and sysctl security hardening
echo -e "${BLUE}[2/5] Applying kernel sysctl hardening...${NC}"
cat <<'EOF' > /etc/sysctl.d/99-homeforge-security.conf
# HomeForge Sysctl Security Configuration
net.ipv4.conf.all.rp_filter = 1
net.ipv4.conf.default.rp_filter = 1
net.ipv4.icmp_echo_ignore_broadcasts = 1
net.ipv4.conf.all.accept_source_route = 0
net.ipv6.conf.all.accept_source_route = 0
net.ipv4.tcp_syncookies = 1
net.ipv4.tcp_max_syn_backlog = 2048
net.ipv4.tcp_synack_retries = 2
fs.protected_hardlinks = 1
fs.protected_symlinks = 1
kernel.dmesg_restrict = 1
# Optimize memory swappiness for legacy nodes
vm.swappiness = 10
EOF

sysctl --system >/dev/null 2>&1 || true

# 3. Configure UFW Firewall
echo -e "${BLUE}[3/5] Configuring firewall baseline...${NC}"
ufw --force reset >/dev/null 2>&1 || true
ufw default deny incoming
ufw default allow outgoing

# Allow SSH (standard port or custom)
ufw allow 22/tcp comment 'SSH Management'

if [ "$ROLE" = "server" ]; then
  # Allow Web HTTP/HTTPS and internal mTLS / NATS
  ufw allow 80/tcp comment 'HTTP Ingress'
  ufw allow 443/tcp comment 'HTTPS Ingress'
  ufw allow 8443/tcp comment 'Internal API mTLS'
  ufw allow 4222/tcp comment 'NATS JetStream'
elif [ "$ROLE" = "scraper" ]; then
  # Scrapers only need outgoing connections and Prometheus metrics on private subnet
  ufw allow from 192.168.0.0/16 to any port 9100 proto tcp comment 'Node Exporter / Metrics'
fi

ufw --force enable

# 4. Create dedicated service user
echo -e "${BLUE}[4/5] Creating service user 'homeforge'...${NC}"
if ! id -u homeforge >/dev/null 2>&1; then
  useradd -r -s /usr/sbin/nologin -d /var/lib/homeforge -m homeforge
fi

# 5. Create directories
mkdir -p /var/log/homeforge /etc/homeforge /var/lib/homeforge/data
chown -R homeforge:homeforge /var/log/homeforge /etc/homeforge /var/lib/homeforge

echo -e "\n${GREEN}=== Node Bootstrap Complete for ($ROLE) ===${NC}"
