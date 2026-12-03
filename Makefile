SHELL:=/bin/sh

CARGO := cargo
COMPOSE ?= $(shell if command -v docker >/dev/null 2>&1 && docker compose version >/dev/null 2>&1; then printf '%s' 'docker compose'; elif command -v podman-compose >/dev/null 2>&1; then printf '%s' 'podman-compose'; fi)
FLOCI_COMPOSE = $(COMPOSE) -f tests/floci/compose.yaml
FLOCI_ENDPOINT ?= http://localhost:4566

.PHONY: all help test test-verbose test-integration fmt lint run build release clean ci docs

help: ## this help
	@awk 'BEGIN {FS = ":.*?## ";  printf "Usage:\n  make \033[36m<target> \033[0m\n\nTargets:\n"} /^[a-zA-Z0-9_-]+:.*?## / {gsub("\\\\n",sprintf("\n%22c",""), $$2);printf "  \033[36m%-20s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

test: ## Run unit tests with nextest
	$(CARGO) nextest run --locked --lib --bins

test-verbose: ## Run unit tests and show output
	$(CARGO) nextest run --locked --lib --bins --no-capture

test-integration: ## Start Floci and run its integration tests
	@if [ -z "$(COMPOSE)" ]; then \
		echo "Neither docker compose nor podman-compose is installed"; \
		exit 1; \
	fi
	@set -eu; \
	cleanup() { $(FLOCI_COMPOSE) down; }; \
	trap cleanup EXIT; \
	$(FLOCI_COMPOSE) up -d; \
	attempts=0; \
	until curl -fsS "$(FLOCI_ENDPOINT)/_localstack/health" >/dev/null; do \
		attempts=$$((attempts + 1)); \
		if [ "$$attempts" -ge 30 ]; then \
			echo "Floci did not become ready within 30 seconds"; \
			$(FLOCI_COMPOSE) logs; \
			exit 1; \
		fi; \
		sleep 1; \
	done; \
	FLOCI_ENDPOINT="$(FLOCI_ENDPOINT)" $(CARGO) nextest run --locked --test floci_oidc --run-ignored only --no-capture

fmt: ## Format code with rustfmt
	$(CARGO) fmt --all --

lint: ## Lint code with clippy
	$(CARGO) clippy -- -D warnings

run: ## Run a specific example (usage: make run EXAMPLE=hello_world)
	$(CARGO) run --release

build: ## Build
	$(CARGO) build

release: ## Build release version
	$(CARGO) build --release

clean: ## Clean build artifacts
	$(CARGO) clean

ci: fmt lint test ## Run all checks for CI

docs: ## Render README.md using glow
	glow README.md
