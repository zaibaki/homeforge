#!/usr/bin/env bash
# HomeForge Developer Toolchain Setup Script
set -euo pipefail

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

echo -e "${BLUE}=== HomeForge Toolchain Setup ===${NC}"

# Check for curl and git
for cmd in curl git make; do
  if ! command -v "$cmd" >/dev/null 2>&1; then
    echo -e "${RED}Error: $cmd is required but not installed.${NC}"
    exit 1
  fi
done

# Check / Install Rust
if ! command -v cargo >/dev/null 2>&1 && [ ! -f "$HOME/.cargo/bin/cargo" ]; then
  echo -e "${YELLOW}Rust not found. Installing rustup...${NC}"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
else
  echo -e "${GREEN}✓ Rust / Cargo found.${NC}"
fi

# Ensure ~/.cargo/bin is in PATH for this shell
if [ -d "$HOME/.cargo/bin" ]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

# Ensure clippy and rustfmt are present
if command -v rustup >/dev/null 2>&1; then
  echo -e "${BLUE}Ensuring clippy and rustfmt components...${NC}"
  rustup component add clippy rustfmt || true
fi

# Check / Install age
if ! command -v age >/dev/null 2>&1; then
  echo -e "${YELLOW}age not found. Checking if package manager or prebuilt binary is available...${NC}"
  if command -v apt-get >/dev/null 2>&1 && [ "$(id -u)" -eq 0 ]; then
    apt-get update -y && apt-get install -y age
  else
    echo -e "${YELLOW}Note: Please install 'age' via your package manager or cargo (cargo install rage)${NC}"
  fi
else
  echo -e "${GREEN}✓ age encryption tool found.${NC}"
fi

# Check Docker
if command -v docker >/dev/null 2>&1; then
  echo -e "${GREEN}✓ Docker is available.${NC}"
else
  echo -e "${YELLOW}Warning: Docker is not installed. Containerized services will not be able to run.${NC}"
fi

echo -e "\n${GREEN}=== Toolchain Setup Complete! ===${NC}"
echo -e "You can now run:"
echo -e "  ${BLUE}make test${NC}   - to run tests across crates"
echo -e "  ${BLUE}make build${NC}  - to compile all binaries"
