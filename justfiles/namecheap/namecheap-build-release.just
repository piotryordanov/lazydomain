# Build namecheap-api crate (release)
# Usage: just namecheap-build-release
# Example: just namecheap-build-release

namecheap-build-release:
    @echo "🔨 Building namecheap-api crate (release)..."
    cargo build --release -p namecheap-api
    @echo "✅ Release build complete!"
