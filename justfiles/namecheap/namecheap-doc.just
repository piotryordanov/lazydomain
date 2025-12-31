# Generate documentation for namecheap-api crate
# Usage: just namecheap-doc
# Example: just namecheap-doc

namecheap-doc:
    @echo "📚 Generating namecheap-api documentation..."
    cargo doc -p namecheap-api --no-deps
    @echo "✅ Documentation generated!"
    @echo "📖 Open: target/doc/namecheap_api/index.html"
