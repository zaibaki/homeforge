#!/usr/bin/env bash
# HomeForge PKI & Development Certificate Generator
set -euo pipefail

CERT_DIR="infra/security/certs"
mkdir -p "$CERT_DIR"

GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m'

echo -e "${BLUE}=== Generating HomeForge Internal PKI & mTLS Certificates ===${NC}"

# 1. Root Certificate Authority (CA)
if [ ! -f "$CERT_DIR/ca.key" ]; then
  echo -e "${BLUE}[1/3] Generating Root CA...${NC}"
  openssl req -x509 -newkey rsa:4096 -days 3650 -nodes \
    -keyout "$CERT_DIR/ca.key" \
    -out "$CERT_DIR/ca.crt" \
    -subj "/CN=HomeForge-Internal-Root-CA/O=HomeForge/OU=Homelab"
  chmod 600 "$CERT_DIR/ca.key"
else
  echo -e "${GREEN}✓ Root CA already exists.${NC}"
fi

# 2. Server Certificate (API Gateway / Ingress)
if [ ! -f "$CERT_DIR/server.key" ]; then
  echo -e "${BLUE}[2/3] Generating Server Certificate...${NC}"
  openssl req -newkey rsa:2048 -nodes \
    -keyout "$CERT_DIR/server.key" \
    -out "$CERT_DIR/server.csr" \
    -subj "/CN=api.homeforge.local/O=HomeForge/OU=Server"

  # Sign with Root CA
  openssl x509 -req -in "$CERT_DIR/server.csr" -CA "$CERT_DIR/ca.crt" -CAkey "$CERT_DIR/ca.key" \
    -CAcreateserial -out "$CERT_DIR/server.crt" -days 825
  rm -f "$CERT_DIR/server.csr"
  chmod 600 "$CERT_DIR/server.key"
else
  echo -e "${GREEN}✓ Server certificate already exists.${NC}"
fi

# 3. Client Certificate (Scraper Agent mTLS)
if [ ! -f "$CERT_DIR/client-agent.key" ]; then
  echo -e "${BLUE}[3/3] Generating Client Agent Certificate...${NC}"
  openssl req -newkey rsa:2048 -nodes \
    -keyout "$CERT_DIR/client-agent.key" \
    -out "$CERT_DIR/client-agent.csr" \
    -subj "/CN=agent-worker-01/O=HomeForge/OU=Agents"

  # Sign with Root CA
  openssl x509 -req -in "$CERT_DIR/client-agent.csr" -CA "$CERT_DIR/ca.crt" -CAkey "$CERT_DIR/ca.key" \
    -CAcreateserial -out "$CERT_DIR/client-agent.crt" -days 825
  rm -f "$CERT_DIR/client-agent.csr"
  chmod 600 "$CERT_DIR/client-agent.key"
else
  echo -e "${GREEN}✓ Client agent certificate already exists.${NC}"
fi

echo -e "\n${GREEN}=== Certificates successfully generated in $CERT_DIR ===${NC}"
