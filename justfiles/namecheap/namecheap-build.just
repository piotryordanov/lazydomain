# Build namecheap-api crate (debug)
# Usage: just namecheap-build
# Example: just namecheap-build

namecheap-build:
    @echo "🔨 Building namecheap-api crate (debug)..."
    cargo build -p namecheap-api
    @echo "✅ Build complete!"
