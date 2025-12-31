# Run clippy linter
# Usage: just clippy
# Example: just clippy

clippy:
    @echo "📎 Running clippy..."
    cargo clippy -- -D warnings
    @echo "✅ Clippy complete!"
