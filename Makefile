.PHONY: help test check wasm wasm-test web web-dev web-test server image-test audit tools

.DEFAULT_GOAL := help

WASM_BINDGEN_VERSION := 0.2.130
WASM_TARGET := wasm32-unknown-unknown
WASM_PACKAGE := packages/wasm/pkg

help:
	@echo "Targets:"
	@echo "  check       Format, lint and test everything but the image"
	@echo "  test        Run the Rust tests"
	@echo "  wasm        Build the browser package into $(WASM_PACKAGE)"
	@echo "  wasm-test   Test the browser package in Node.js"
	@echo "  web         Build the web app into apps/web/dist"
	@echo "  web-dev     Run the web app on port 4000"
	@echo "  web-test    Try the built web app in Google Chrome"
	@echo "  server      Run the optional web service on port 3000"
	@echo "  image-test  Build the service's container image and try it (needs Docker)"
	@echo "  audit       Dependency advisories, licenses and sources (needs cargo-deny, pnpm and the network)"
	@echo "  tools       Install what the browser package and the web app need"

test:
	cargo test --workspace

check:
	cargo fmt --all
	cargo clippy --workspace --all-targets --all-features -- -D warnings
	bash scripts/lint-rust-imports.sh
	node scripts/boundaries.mjs
	$(MAKE) --no-print-directory test wasm-test
	pnpm check:fix
	pnpm type-check
	$(MAKE) --no-print-directory web-test

wasm:
	CARGO_PROFILE_RELEASE_STRIP=none cargo build --locked -p arke-wasm --release --target $(WASM_TARGET)
	wasm-bindgen --target web --omit-default-module-path --remove-name-section --remove-producers-section \
		--out-dir $(WASM_PACKAGE) target/$(WASM_TARGET)/release/arke_wasm.wasm

wasm-test: wasm
	node --test packages/wasm/tests/browser.test.mjs

web: wasm
	pnpm --filter @arke/web build

web-dev: wasm
	pnpm --filter @arke/web dev

web-test: web
	pnpm --filter @arke/web e2e

server:
	cargo run -p arke-api

image-test:
	bash scripts/test-image.sh

audit:
	cargo deny check
	pnpm audit --prod

tools:
	rustup target add $(WASM_TARGET)
	cargo install --locked wasm-bindgen-cli --version $(WASM_BINDGEN_VERSION)
	pnpm install --frozen-lockfile
