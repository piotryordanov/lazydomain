# Check namecheap-api crate without building
# Usage: just namecheap-check
# Example: just namecheap-check

namecheap-check:
    @echo "🔍 Checking namecheap-api crate..."
    cargo check -p namecheap-api
    @echo "✅ Check complete!"
