# Check code compilation without building
# Usage: just check
# Example: just check

check:
    @echo "🔍 Checking LazyDomain..."
    cargo check
    @echo "✅ Check complete!"
