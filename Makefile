.PHONY: help headless-bin clean

help:
	@echo "Targets:"
	@echo "  headless-bin   Build headless wrapper CLI binary"
	@echo "  clean          Remove build artifacts"

headless-bin:
	cargo build --release -p codex-app-transfer-headless
	@echo ""
	@echo "✓ Built: target/release/codex-app-transfer-headless"

clean:
	rm -rf target dist release .release-signing .tmp
