# Record the automated demo (alphainnovationlabs → aktek → cache navigation)
# Usage: just demo-record
# Example: just demo-record
demo-record:
    #!/usr/bin/env bash
    set -euo pipefail
    
    echo "📹 Recording automated demo..."
    
    # Check if VHS is installed
    if ! command -v vhs >/dev/null 2>&1; then
        echo "⚠️  VHS not found. Installing via Homebrew..."
        brew install vhs
    fi
    
    # Create demo directory if it doesn't exist
    mkdir -p demo
    
    # Check if demo.tape exists
    if [ ! -f demo/demo.tape ]; then
        echo "❌ Error: demo/demo.tape not found"
        exit 1
    fi
    
    # Record the demo
    vhs demo/demo.tape
    
    echo "✅ Demo recorded!"
    echo "📹 GIF: demo/lazydomain-demo.gif ($(du -h demo/lazydomain-demo.gif | cut -f1))"
    echo "🎥 MP4: demo/lazydomain-demo.mp4 ($(du -h demo/lazydomain-demo.mp4 | cut -f1))"

# Record an interactive manual demo session
# Usage: just demo-interactive
# Example: just demo-interactive
demo-interactive:
    @echo "🎬 Starting interactive demo recording..."
    @echo "📝 You'll control the app manually"
    @echo "⏹️  Press Ctrl+D when done recording"
    @echo ""
    @mkdir -p demo
    asciinema rec demo/lazydomain-demo.cast
    @echo "✅ Demo recorded to demo/lazydomain-demo.cast"

# Replay the interactive demo
# Usage: just demo-replay
# Example: just demo-replay
demo-replay:
    @echo "▶️  Replaying interactive demo..."
    @if [ ! -f demo/lazydomain-demo.cast ]; then \
        echo "❌ Error: demo/lazydomain-demo.cast not found. Run 'just demo-interactive' first"; \
        exit 1; \
    fi
    asciinema play demo/lazydomain-demo.cast

# Upload demo to asciinema.org
# Usage: just demo-upload
# Example: just demo-upload
demo-upload:
    @echo "☁️  Uploading demo to asciinema.org..."
    @if [ ! -f demo/lazydomain-demo.cast ]; then \
        echo "❌ Error: demo/lazydomain-demo.cast not found. Run 'just demo-interactive' first"; \
        exit 1; \
    fi
    asciinema upload demo/lazydomain-demo.cast
    @echo "✅ Demo uploaded!"

# Convert interactive demo to GIF (requires agg)
# Usage: just demo-gif
# Example: just demo-gif
demo-gif:
    #!/usr/bin/env bash
    set -euo pipefail
    
    echo "🎨 Converting lazydomain-demo.cast to GIF..."
    
    mkdir -p demo
    
    if [ ! -f demo/lazydomain-demo.cast ]; then
        echo "❌ Error: demo/lazydomain-demo.cast not found. Run 'just demo-interactive' first"
        exit 1
    fi
    
    if ! command -v agg >/dev/null 2>&1; then
        echo "⚠️  agg not found. Installing..."
        cargo install --git https://github.com/asciinema/agg
    fi
    
    agg demo/lazydomain-demo.cast demo/lazydomain-demo-interactive.gif
    echo "✅ GIF created: demo/lazydomain-demo-interactive.gif"
    echo "📊 File size: $(du -h demo/lazydomain-demo-interactive.gif | cut -f1)"

# Remove all demo files
# Usage: just demo-clean
# Example: just demo-clean
demo-clean:
    @echo "🧹 Cleaning demo files..."
    @rm -rf demo/
    @echo "✅ Demo files removed"
