# Record an interactive demo session
# Usage: just demo-record
# Example: just demo-record
demo-record:
    @echo "🎬 Starting interactive demo recording..."
    @echo "Press Ctrl+D when done recording"
    asciinema rec demo.cast
    @echo "✅ Demo recorded to demo.cast"

# Record an automated scripted demo
# Usage: just demo-script
# Example: just demo-script
demo-script:
    @echo "📹 Recording automated demo..."
    vhs demo.tape
    @echo "✅ Demo recorded to demo.gif"

# Replay the recorded demo
# Usage: just demo-replay
# Example: just demo-replay
demo-replay:
    @echo "▶️  Replaying demo..."
    asciinema play demo.cast

# Upload demo to asciinema.org
# Usage: just demo-upload
# Example: just demo-upload
demo-upload:
    @echo "☁️  Uploading demo to asciinema.org..."
    asciinema upload demo.cast
    @echo "✅ Demo uploaded!"

# Convert demo to GIF (requires agg)
# Usage: just demo-gif
# Example: just demo-gif
demo-gif:
    @echo "🎨 Converting demo.cast to GIF..."
    @if ! command -v agg >/dev/null 2>&1; then \
        echo "⚠️  agg not found. Installing..."; \
        cargo install --git https://github.com/asciinema/agg; \
    fi
    agg demo.cast demo-recording.gif
    @echo "✅ GIF created: demo-recording.gif"

# Remove all demo files
# Usage: just demo-clean
# Example: just demo-clean
demo-clean:
    @echo "🧹 Cleaning demo files..."
    @rm -f demo.cast demo.gif demo-recording.gif
    @echo "✅ Demo files removed"
