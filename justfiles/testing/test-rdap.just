# Run RDAP regression tests (requires network)
# Usage: just test-rdap
# Example: just test-rdap

test-rdap:
    @echo "🧪 Running RDAP regression tests..."
    @echo "⚠️  Note: These tests make real network calls to RDAP servers"
    cargo test --test rdap_checking
    @echo "✅ RDAP tests complete!"
