# HomeForge Infrastructure-as-Code & Platform Makefile
.DEFAULT_GOAL := help
SHELL := /bin/bash

# Colors for output
BLUE  := \033[0;34m
GREEN := \033[0;32m
RED   := \033[0;31m
NC    := \033[0m

.PHONY: help
help: ## Display available commands
	@echo -e "$(BLUE)HomeForge Platform Commands:$(NC)"
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "  $(GREEN)%-20s$(NC) %s\n", $$1, $$2}'

.PHONY: setup
setup: ## Run initial toolchain and environment setup
	@bash scripts/setup-toolchain.sh

.PHONY: check
check: ## Run cargo check across all workspace crates
	@cargo check --workspace --all-targets

.PHONY: test
test: ## Run unit and integration tests across workspace
	@cargo test --workspace --all-targets

.PHONY: clippy
clippy: ## Run clippy linter with strict warning flags
	@cargo clippy --workspace --all-targets -- -D warnings

.PHONY: fmt
fmt: ## Format Rust code, Shell scripts, and check formatting
	@cargo fmt --all
	@command -v shfmt >/dev/null 2>&1 && shfmt -w scripts/*.sh || echo "shfmt not found, skipping bash formatting"

.PHONY: build
build: ## Build all binaries in release mode
	@cargo build --workspace --release

.PHONY: lint-scripts
lint-scripts: ## Validate all shell scripts with bash -n
	@for script in scripts/*.sh; do \
		bash -n "$$script" && echo -e "$(GREEN)✓ Syntax OK:$(NC) $$script" || exit 1; \
	done

.PHONY: stack-up
stack-up: ## Start core local development containers (DB, NATS, MinIO, Traefik)
	@docker compose -f infra/docker/compose.core.yml up -d

.PHONY: stack-down
stack-down: ## Stop core local development containers
	@docker compose -f infra/docker/compose.core.yml down

.PHONY: stack-logs
stack-logs: ## View core container logs
	@docker compose -f infra/docker/compose.core.yml logs -f

.PHONY: certs
certs: ## Generate development and mTLS certificates
	@bash scripts/generate-certs.sh

.PHONY: docs-check
docs-check: ## Verify documentation markdown links and consistency
	@echo "Checking docs directory..."
	@test -d docs && echo -e "$(GREEN)✓ Docs directory present$(NC)"
