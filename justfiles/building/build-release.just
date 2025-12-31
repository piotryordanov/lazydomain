# Build release binary with optimizations
# Usage: just build-release
# Example: just build-release

build-release:
    @echo "🔨 Building LazyDomain (release)..."
    cargo build --release -p lazydomain
    @echo "✅ Release build complete! Binary at: target/release/lazydomain"
