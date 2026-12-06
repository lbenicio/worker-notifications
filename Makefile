APP := worker-notifications
BUMP ?=
CARGO ?= cargo
WRANGLER ?= npx --yes wrangler@4

.DEFAULT_GOAL := help

.PHONY: help validate fmt fmt-check lint build deploy migrate dev preview deps version clean release changelog test queue-create

help: ## Show available targets
	@awk 'BEGIN {FS = ":.*##"} /^[a-zA-Z0-9_.-]+:.*##/ {printf "\033[36m%-18s\033[0m %s\n", $$1, $$2}' $(MAKEFILE_LIST)

version: ## Print the project version
	@python3 scripts/release.py --version

release: ## Prepare a patch, minor, or major release (make release BUMP=minor)
	@test -n "$(BUMP)" || { printf 'Usage: make release BUMP=patch|minor|major\n' >&2; exit 2; }
	@python3 scripts/release.py "$(BUMP)"

changelog: ## Create a missing CHANGELOG.md from Git tags and commit subjects
	@python3 scripts/release.py --bootstrap

validate: fmt-check lint build ## Run formatting, lint, and Worker build

deps: ## Fetch locked Rust dependencies
	$(CARGO) fetch --locked

fmt: ## Format Rust source files
	$(CARGO) fmt --all

fmt-check: ## Check Rust formatting without changing files
	$(CARGO) fmt --all -- --check

lint: ## Run Clippy and check the WebAssembly target
	$(CARGO) clippy --all-targets --locked -- -D warnings
	$(CARGO) check --target wasm32-unknown-unknown --locked

test: ## Run Rust unit tests
	$(CARGO) test --locked

build: ## Build the Cloudflare Worker
	bash scripts/build.sh

dev: ## Build and start Wrangler local development
	$(MAKE) build
	$(WRANGLER) dev --local --config wrangler.toml

preview: ## Preview the Worker locally with Wrangler
	$(MAKE) build
	$(WRANGLER) dev --local --config wrangler.toml

migrate: ## Apply pending remote D1 migrations
	$(WRANGLER) d1 migrations apply notifications --remote --config wrangler.toml

deploy: build ## Apply migrations and deploy the Worker
	bash scripts/deploy.sh

queue-create: ## Create the notification queue and its dead-letter queue
	$(WRANGLER) queues create notifications
	$(WRANGLER) queues create notifications-dead-letter

clean: ## Remove generated Worker build and Rust targets
	rm -rf build
	$(CARGO) clean
