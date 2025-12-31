# Run unit tests only
# Usage: just test-unit
# Example: just test-unit

test-unit:
    @echo "🧪 Running unit tests..."
    cargo test --lib
    @echo "✅ Unit tests passed!"
