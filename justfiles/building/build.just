# Build debug binary
# Usage: just build
# Example: just build

build:
    @echo "🔨 Building LazyDomain (debug)..."
    cargo build -p lazydomain
    @echo "✅ Build complete!"
