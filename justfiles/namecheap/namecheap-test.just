# Run all tests for namecheap-api crate
# Usage: just namecheap-test
# Example: just namecheap-test

namecheap-test:
    @echo "🧪 Running namecheap-api tests..."
    cargo test -p namecheap-api
    @echo "✅ All tests passed!"
