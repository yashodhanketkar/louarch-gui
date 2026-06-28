.PHONY: all build run test clean docs install uninstall

run:
	@echo "Running the project..."
	@cargo run

build:
	@echo "Building Rust project..."
	@cargo build

release:
	@echo "Building Rust project in release mode..."
	@cargo build --release

test:
	@echo "Running tests..."
	@cargo test

release-mini: release
	@echo "Building Rust project in release mode with upx..."
	@upx --best --lzma target/release/louarch-gui

clean:
	@echo "Cleaning build artifacts..."
	@cargo clean
	@rm -rf target
	@rm -rf .cargo

install:
	@echo "Installing the project..."
	@sudo install -m 755 ./target/release/louarch-gui /usr/bin/louarch-gui

docs:
	@echo "Building documentation..."
	cargo doc --no-deps --document-private-items

uninstall:
	@echo "Uninstalling the project..."
	@sudo rm /usr/bin/louarch-gui


help:
	@echo "Usage: make [target]"
	@echo "      all: Build the project"
	@echo "    build: Build the project"
	@echo "  release: Build the project in release mode"
	@echo "      run: Run the project"
	@echo "     test: Run the tests"
	@echo "    clean: Clean the build artifacts"
	@echo "     docs: Build the documentation"
	@echo "     Install: Install the project"
	@echo "   uninstall: Uninstall the project"
