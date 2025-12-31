# Run all namecheap-api verification checks
# Usage: just namecheap
# Example: just namecheap

namecheap:
    @echo "🚀 Running all namecheap-api checks..."
    @echo ""
    @just namecheap-check
    @echo ""
    @just namecheap-clippy
    @echo ""
    @just namecheap-test
    @echo ""
    @just namecheap-doc
    @echo ""
    @echo "✅ All namecheap-api checks passed!"
