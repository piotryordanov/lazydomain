# Install binary to PATH globally
# Usage: just install
# Example: just install

install:
    @echo "📦 Installing LazyDomain globally..."
    cargo install --path crates/lazydomain
    @echo "✅ LazyDomain installed! Run with: lazydomain"
