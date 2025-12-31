# Run clippy on namecheap-api crate
# Usage: just namecheap-clippy
# Example: just namecheap-clippy

namecheap-clippy:
    @echo "📎 Running clippy on namecheap-api..."
    cargo clippy -p namecheap-api -- -D warnings
    @echo "✅ Clippy checks passed!"
