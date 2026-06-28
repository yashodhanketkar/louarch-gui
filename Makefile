build:
	@cargo build

release:
	@cargo build --release

release-mini: release
	@upx --best --lzma target/release/louarch-gui

run:
	@cargo run

clean:
	@cargo clean
	@rm -rf target
	@rm -rf .cargo
