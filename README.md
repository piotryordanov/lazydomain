# LazyDomain 🚀

**The first true TUI for domain availability checking and management**

LazyDomain brings the power of modern TUI frameworks (like lazygit and lazydocker) to domain management. Check domain availability across multiple TLDs, export results, and manage your domain search workflow—all from your terminal.

## Features ✨

- ✅ **Interactive TUI** - Beautiful terminal interface built with Ratatui
- ✅ **Multi-TLD Checking** - Check domains across multiple TLDs simultaneously
- ✅ **RDAP Protocol** - Fast, modern domain checking using RDAP (WHOIS fallback planned)
- ✅ **TLD Presets** - Startup, Enterprise, Tech, Popular, and custom presets
- ✅ **Export Results** - Save results to JSON or CSV
- ✅ **Keyboard-Driven** - Fast navigation with vim-style keybindings
- ✅ **Real-time Results** - See availability status as checks complete

## Installation 📦

### From Source

```bash
# Clone the repository
git clone https://github.com/yourusername/lazydomain.git
cd lazydomain

# Install with cargo
cargo install --path .

# Or use just
just install
```

### From crates.io (coming soon)

```bash
cargo install lazydomain
```

## Quick Start 🏃

```bash
# Run the TUI
lazydomain

# Or with just
just dev

# Or with cargo
cargo run -p lazydomain
```

### Usage

1. **Type a domain name** - Just start typing (e.g., "myapp")
2. **Press Enter** - Check availability across all TLDs in the current preset
3. **Navigate results** - Use ↑/↓ arrow keys
4. **View details** - Select a result to see full information
5. **Export** - Press `e` to export results to JSON
6. **Quit** - Press `q` or `Esc`

## Keyboard Shortcuts ⌨️

### Basic Navigation
| Key | Action |
|-----|--------|
| Type | Search for domain |
| Enter | Check domain availability |
| ↑/↓ | Navigate results |
| Ctrl+X | Export results to JSON |
| q / Esc | Quit application |

### Terminal-Style Editing (in search field)
| Key | Action |
|-----|--------|
| Ctrl+W | Delete previous word |
| Ctrl+U | Undo last change |
| Ctrl+K | Delete from cursor to end of line |
| Ctrl+A | Jump to beginning of line |
| Ctrl+E | Jump to end of line |
| Ctrl+F / → | Move forward one character |
| Ctrl+B / ← | Move backward one character |
| Alt+F | Move forward one word |
| Alt+B | Move backward one word |
| Ctrl+D | Delete next character |
| Ctrl+H / Backspace | Delete previous character |

## TLD Presets 🎯

LazyDomain includes curated TLD presets:

- **Startup** - `.io`, `.co`, `.app`, `.dev`, `.tech`, `.ai`
- **Enterprise** - `.com`, `.net`, `.org`, `.biz`, `.pro`
- **Tech** - `.dev`, `.app`, `.cloud`, `.digital`, `.tech`, `.codes`
- **Popular** - `.com`, `.net`, `.org`, `.io`, `.co`, `.xyz`
- **All** - 25+ TLDs across all categories

## Configuration ⚙️

LazyDomain stores its configuration at `~/.config/lazydomain/config.toml`:

```toml
concurrency = 10
default_preset = "Popular"
theme = "dark"
```

## Development 🛠️

### Prerequisites

- Rust 1.70+ (2021 edition)
- Just (optional, for task runner)

### Build & Run

```bash
# Development mode
just dev

# or
cargo run -p lazydomain

# Build release binary
just build-release

# Run tests
just test

# Run clippy
just clippy

# Format code
just fmt
```

### Project Structure

```
lazydomain/
├── Cargo.toml           # Workspace configuration
├── crates/
│   ├── lazydomain/      # Main TUI application
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs          # Entry point
│   │   │   ├── app.rs           # Main TUI application
│   │   │   ├── checker.rs       # RDAP/WHOIS clients
│   │   │   ├── config.rs        # Configuration management
│   │   │   ├── types.rs         # Core data types
│   │   │   ├── ui.rs            # UI components
│   │   │   ├── export.rs        # Export functionality
│   │   │   ├── error/           # Error types
│   │   │   └── constants.rs     # Application constants
│   │   └── tests/               # Integration tests
│   └── namecheap-api/   # Namecheap API client library
│       ├── Cargo.toml
│       ├── src/
│       └── examples/
├── justfiles/           # Just recipes
└── .context/            # Task tracking & reference docs
```

## Roadmap 🗺️

### MVP (Current)
- [x] Basic TUI with search
- [x] Multi-TLD checking
- [x] RDAP protocol support
- [x] TLD presets
- [x] JSON/CSV export
- [x] Configuration file

### Post-MVP
- [ ] WHOIS fallback protocol
- [ ] Concurrent domain checking
- [ ] Domain monitoring/watching
- [ ] Notifications (Telegram, Discord, Email)
- [ ] Namecheap integration for registration
- [ ] Multiple registrar support
- [ ] Themes and customization
- [ ] Bulk checking from file
- [ ] Advanced filtering/sorting

## Inspiration 💡

LazyDomain is inspired by successful TUI applications:
- **lazygit** (⭐ 50k) - Git TUI
- **lazydocker** (⭐ 36k) - Docker TUI
- **k9s** (⭐ 26k) - Kubernetes TUI

And domain checking tools:
- **domain-check** (Rust) - CLI domain checker
- **DomainChecker** (Python) - Monitoring tool

## Contributing 🤝

Contributions are welcome! Please feel free to submit a Pull Request.

## License 📄

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

## Acknowledgments 🙏

- Built with [Ratatui](https://ratatui.rs/) - Rust TUI framework
- Inspired by the lazy* family of TUI apps
- RDAP protocol support via reqwest

---

**Made with ❤️ by Alpha Innovation Labs**
