# Run integration tests
# Usage: just test-integration
# Example: just test-integration

test-integration:
    @echo "🧪 Running integration tests..."
    cargo test --test '*'
    @echo "✅ Integration tests passed!"
