# Uninstall binary from PATH globally
# Usage: just uninstall
# Example: just uninstall

uninstall:
    @echo "🗑️  Uninstalling LazyDomain..."
    cargo uninstall lazydomain
    @echo "✅ LazyDomain uninstalled!"
