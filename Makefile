.PHONY: build release fmt fmt-check clippy test ci install uninstall clean

build:
	cargo build --workspace

release:
	cargo build --workspace --release

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

clippy:
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace

# Mirror of CI: everything must be green before a commit lands.
ci: fmt-check clippy test
	@echo "ci: all green"

install: release
	sudo ./target/release/spotlightd-be-gone install

uninstall:
	sudo ./target/release/spotlightd-be-gone uninstall || true

clean:
	cargo clean
