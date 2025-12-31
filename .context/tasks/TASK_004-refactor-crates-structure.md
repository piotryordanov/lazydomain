---
task_id: TASK_004
title: Refactor Project Structure to Use crates/ Directory
project: lazydomain
created: "2024-12-31"
status: planned
---

# TASK_004: Refactor Project Structure to Use crates/ Directory

## Summary

Refactor the lazydomain project to follow the standard Rust workspace pattern with a `crates/` directory AND ensure all code meets the standards defined in `.context/_reference/rules/rs.md`. This includes:
1. Moving main application code and namecheap-api crate under `crates/`
2. Restructuring code to follow one-item-per-file pattern
3. Organizing structs/enums into proper directory structures with `methods/`, `constructors/`, `traits/`
4. Adding comprehensive documentation and tests
5. Improving project organization and scalability for future growth

## Current Structure

```
lazydomain/
├── Cargo.toml                    # Workspace root with package config
├── src/                          # Main application code
│   ├── main.rs
│   ├── lib.rs
│   ├── app.rs
│   ├── checker.rs
│   ├── config.rs
│   ├── ui.rs
│   └── ...
├── namecheap-api/                # Namecheap API crate
│   ├── Cargo.toml
│   ├── src/
│   └── examples/
├── tests/                        # Integration tests for main app
│   └── rdap_checking.rs
└── justfiles/                    # Just command files
```

## Target Structure

```
lazydomain/
├── Cargo.toml                    # Pure workspace config (no package)
├── crates/
│   ├── lazydomain/               # Main TUI application
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── lib.rs
│   │   │   ├── app.rs
│   │   │   ├── checker.rs
│   │   │   ├── config.rs
│   │   │   ├── ui.rs
│   │   │   └── ...
│   │   └── tests/
│   │       └── rdap_checking.rs
│   └── namecheap-api/            # Namecheap API client
│       ├── Cargo.toml
│       ├── src/
│       ├── examples/
│       └── tests/
└── justfiles/                    # Just command files
```

## Goals

### Workspace Structure
1. **Improve Organization**: Group all crates under a single `crates/` directory
2. **Better Scalability**: Easy to add new crates in the future (e.g., `crates/rdap-client`, `crates/shared-types`)
3. **Standard Pattern**: Follow Rust community conventions for multi-crate projects

### Code Quality (per `.context/_reference/rules/rs.md`)
4. **One Item Per File**: Each function, struct, enum, type gets its own file
5. **Proper Type Organization**: All structs use `methods/`, `constructors/`, `traits/` directories
6. **Comprehensive Documentation**: All public items documented with examples
7. **Complete Testing**: Every function has tests in `tests/` subdirectories
8. **Proper Error Handling**: Use `thiserror` for library errors, `anyhow` for application errors

### Functionality
9. **Maintain Functionality**: All existing functionality must continue to work
10. **Update References**: Fix all import paths, justfile commands, and documentation

## Implementation Steps

### Phase 1: Preparation (5 min)
1. Create feature branch: `git checkout -b refactor/crates-structure-and-standards`
2. Verify current state works: `cargo build && cargo test`
3. Review `.context/_reference/rules/rs.md` standards
4. Audit current code for violations

### Phase 2: Create Directory Structure (10 min)
1. Create `crates/` directory
2. Create `crates/lazydomain/` directory
3. Move `src/` → `crates/lazydomain/src/` using `git mv`
4. Move `tests/` → `crates/lazydomain/tests/` using `git mv`
5. Move `namecheap-api/` → `crates/namecheap-api/` using `git mv`

### Phase 3: Update Cargo Configuration (10 min)
1. Create `crates/lazydomain/Cargo.toml` by copying sections from root
2. Update root `Cargo.toml`:
   - Keep only `[workspace]` section
   - Update `members = ["crates/lazydomain", "crates/namecheap-api"]`
   - Remove `[package]`, `[lib]`, `[[bin]]`, `[dependencies]`, `[dev-dependencies]`
3. Verify: `cargo build`

### Phase 4: Update Just Commands (15 min)
Update paths in justfiles:
- `justfiles/namecheap/namecheap-list.just`: `--manifest-path crates/namecheap-api/Cargo.toml`
- `justfiles/namecheap/namecheap-dns.just`: `--manifest-path crates/namecheap-api/Cargo.toml`
- `justfiles/development/dev.just`: `cargo run -p lazydomain`
- `justfiles/building/build.just`: `cargo build -p lazydomain`
- `justfiles/building/build-release.just`: `cargo build --release -p lazydomain`
- All other commands that reference cargo operations

### Phase 5: Update Documentation (10 min)
- Update `README.md` with new structure
- Update `NAMECHEAP_SETUP.md` with new paths
- Update `namecheap-api/examples/README.md` → `crates/namecheap-api/examples/README.md`
- Update any other docs referencing file paths

### Phase 6: Refactor Code to Meet Standards (60 min)

#### 6.1 Audit Current Code Structure
Identify violations of `.context/_reference/rules/rs.md`:
- [ ] List all structs that have impl blocks in `mod.rs` (should be in `constructors/`, `methods/`, `traits/`)
- [ ] List all multi-function files (should be one function per file)
- [ ] List all public items without documentation
- [ ] List all functions without tests
- [ ] Check error handling (should use `thiserror` for libs, `anyhow` for apps)

#### 6.2 Refactor Main Application (`crates/lazydomain/src/`)

**Current violations (examples)**:
- `app.rs` - Multiple functions and struct in one file
- `checker.rs` - `RdapClient` struct with impl blocks in same file
- `ui.rs` - Multiple render functions in one file
- `types.rs` - Multiple types in one file

**Target structure**:
```
crates/lazydomain/src/
├── main.rs                      # Minimal - just main() and module imports
├── lib.rs                       # Re-exports only
├── app/
│   ├── mod.rs                   # App struct definition only
│   ├── constructors/
│   │   ├── mod.rs
│   │   ├── new.rs              # impl App::new()
│   │   └── tests/
│   ├── methods/
│   │   ├── mod.rs
│   │   ├── run.rs              # impl App::run()
│   │   ├── handle_event.rs     # impl App::handle_event()
│   │   ├── search_domains.rs   # impl App::search_domains()
│   │   └── tests/
│   └── traits/
│       ├── mod.rs
│       └── default.rs          # impl Default for App
├── checker/
│   ├── mod.rs                   # RdapClient struct definition only
│   ├── constructors/
│   │   ├── mod.rs
│   │   ├── new.rs
│   │   └── tests/
│   ├── methods/
│   │   ├── mod.rs
│   │   ├── check_domain.rs
│   │   ├── verify_with_dns.rs
│   │   └── tests/
│   └── traits/
│       └── mod.rs
├── ui/
│   ├── mod.rs                   # Re-exports only
│   ├── render_app.rs            # fn render_app()
│   ├── render_input.rs          # fn render_input()
│   ├── render_results.rs        # fn render_results()
│   └── tests/
│       ├── mod.rs
│       └── render_app.test_renders_correctly.rs
├── types/
│   ├── mod.rs                   # Re-exports only
│   ├── check_result/            # CheckResult struct
│   │   ├── mod.rs
│   │   ├── constructors/
│   │   └── methods/
│   ├── domain/                  # Domain struct
│   │   ├── mod.rs
│   │   ├── constructors/
│   │   └── methods/
│   ├── tld_preset/              # TldPreset enum
│   │   └── mod.rs               # Simple enum, single file OK
│   └── app_state/               # AppState enum
│       └── mod.rs               # Simple enum, single file OK
├── config/
│   ├── mod.rs                   # Config struct definition
│   ├── constructors/
│   ├── methods/
│   └── traits/
├── error/
│   └── mod.rs                   # Error enum with thiserror
├── constants.rs                 # All constants together
└── cache.rs                     # Cache functions
```

#### 6.3 Refactor Namecheap API (`crates/namecheap-api/src/`)

**Current violations**:
- Client, Contact, Domain, DnsRecord, RegistrationResult all have impl blocks in `mod.rs`
- Missing comprehensive tests
- Missing documentation on some items

**Target structure**: Already mostly good, but ensure:
- [ ] All structs follow directory pattern
- [ ] All public items have documentation
- [ ] All methods have tests in `tests/` subdirectories

#### 6.4 Add Documentation
- [ ] Add doc comments to all public structs
- [ ] Add doc comments to all public functions
- [ ] Add doc comments to all public enums
- [ ] Include `# Arguments`, `# Returns`, `# Errors`, `# Example` sections
- [ ] Add module-level documentation (`//!`) to `mod.rs` files

#### 6.5 Add Tests
- [ ] Create `tests/` subdirectories for all `methods/`, `constructors/`, `traits/`
- [ ] One test file per test case: `function_name.test_specific_behavior.rs`
- [ ] Test happy path, edge cases, error conditions
- [ ] Ensure all 27 existing tests still pass

### Phase 7: Testing & Validation (10 min)
Test all functionality:
```bash
# Build
cargo build                           # Workspace build
cargo build -p lazydomain            # Main crate
cargo build -p namecheap-api         # API crate
cargo build --release -p lazydomain  # Release build

# Test
cargo test                            # All tests
cargo test -p lazydomain             # Main crate tests
cargo test -p namecheap-api          # API crate tests

# Just commands
just dev                              # Run TUI
just build                            # Build debug
just build-release                    # Build release
just test                             # Run tests
just namecheap-list                   # Namecheap command
just namecheap-dns example.com        # Namecheap command

# Quality
cargo clippy --workspace              # No warnings
cargo doc --workspace --no-deps       # Docs build
cargo fmt --check                     # Format check

# Run binary
cargo run -p lazydomain              # Should launch TUI
```

## File System Diff

```diff
lazydomain/
- ├── Cargo.toml                              # ~ Pure workspace config (remove package/deps)
- ├── src/                                    # - MOVE to crates/lazydomain/src/
- ├── tests/                                  # - MOVE to crates/lazydomain/tests/
- ├── namecheap-api/                          # - MOVE to crates/namecheap-api/
+ ├── crates/                                 # + NEW directory
+ │   ├── lazydomain/                         # + NEW (moved from root)
+ │   │   ├── Cargo.toml                      # + NEW (from root Cargo.toml)
+ │   │   ├── src/                            # + MOVED from /src/
+ │   │   └── tests/                          # + MOVED from /tests/
+ │   └── namecheap-api/                      # + MOVED from /namecheap-api/
├── justfiles/
│   ├── development/
│   │   └── dev.just                          # ~ Update: cargo run -p lazydomain
│   ├── building/
│   │   ├── build.just                        # ~ Update: cargo build -p lazydomain
│   │   └── build-release.just                # ~ Update: cargo build --release -p lazydomain
│   ├── namecheap/
│   │   ├── namecheap-list.just              # ~ Update --manifest-path
│   │   └── namecheap-dns.just               # ~ Update --manifest-path
│   └── ...
├── .context/
│   └── tasks/
+       └── TASK_004-refactor-crates-structure.md  # + This file
- ├── README.md                               # ~ Update structure documentation
- └── NAMECHEAP_SETUP.md                      # ~ Update paths
```

## Git Commands

Use `git mv` to preserve history:

```bash
# Create crates directory
mkdir -p crates/lazydomain

# Move main app code
git mv src crates/lazydomain/
git mv tests crates/lazydomain/

# Move namecheap-api
git mv namecheap-api crates/

# Verify moves
git status
```

## Root Cargo.toml Changes

**Before**:
```toml
[workspace]
members = [".", "namecheap-api"]
resolver = "2"

[package]
name = "lazydomain"
version = "0.1.0"
edition = "2021"
# ... more package config ...

[lib]
name = "lazydomain"
path = "src/lib.rs"

[[bin]]
name = "lazydomain"
path = "src/main.rs"

[dependencies]
# ... dependencies ...

[dev-dependencies]
# ... dev dependencies ...
```

**After**:
```toml
[workspace]
members = ["crates/lazydomain", "crates/namecheap-api"]
resolver = "2"

# That's it! No package config in root anymore
```

## crates/lazydomain/Cargo.toml

**New file** (extracted from root Cargo.toml):
```toml
[package]
name = "lazydomain"
version = "0.1.0"
edition = "2021"
authors = ["Alpha Innovation Labs"]
description = "The first true TUI for domain availability checking and management"
license = "MIT OR Apache-2.0"
repository = "https://github.com/yourusername/lazydomain"
keywords = ["domain", "tui", "whois", "rdap", "dns"]
categories = ["command-line-utilities"]

[lib]
name = "lazydomain"
path = "src/lib.rs"

[[bin]]
name = "lazydomain"
path = "src/main.rs"

[dependencies]
# TUI Framework
ratatui = "0.29"
crossterm = "0.28"
tui-textarea = "0.7"

# Async Runtime
tokio = { version = "1.40", features = ["full"] }

# Error Handling
thiserror = "1.0"
anyhow = "1.0"

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"
csv = "1.3"

# HTTP Client for RDAP
reqwest = { version = "0.12", features = ["json"] }

# Domain/Network
trust-dns-resolver = "0.23"

# CLI
clap = { version = "4.5", features = ["derive"] }

# Utilities
chrono = { version = "0.4", features = ["serde"] }
dirs = "5.0"

[dev-dependencies]
mockall = "0.13"
proptest = "1.4"
```

## Just Command Updates

### justfiles/development/dev.just
```diff
- cargo run
+ cargo run -p lazydomain
```

### justfiles/building/build.just
```diff
- cargo build
+ cargo build -p lazydomain
```

### justfiles/building/build-release.just
```diff
- cargo build --release
+ cargo build --release -p lazydomain
```

### justfiles/namecheap/namecheap-list.just
```diff
- cargo run --example list_domains --manifest-path namecheap-api/Cargo.toml
+ cargo run --example list_domains --manifest-path crates/namecheap-api/Cargo.toml
```

### justfiles/namecheap/namecheap-dns.just
```diff
- cargo run --example get_dns --manifest-path namecheap-api/Cargo.toml
+ cargo run --example get_dns --manifest-path crates/namecheap-api/Cargo.toml
```

## Coding Standards to Apply

Per `.context/_reference/rules/rs.md`:

### File Organization
- **One item per file**: Each struct, function, enum in its own file
- **Filename matches item**: `CheckResult` → `check_result/mod.rs`
- **main.rs is minimal**: Only `main()` and module imports

### Type Organization
- **ALL structs use directory structure**: Even simple data holders
- **Struct definition in mod.rs only**: No impl blocks
- **methods/** - Instance methods (`&self`, `&mut self`)
- **constructors/** - Constructors (`new`, `builder`, `with_*`)
- **traits/** - Trait implementations
- **Each file has own tests**: `tests/` subdirectory with test files

### Simple enums
- **Single file OK**: For enums with just variants
- **Directory structure**: Only if enum has multiple impl blocks/methods

### Documentation
- **All public items**: Must have doc comments
- **Required sections**: `# Arguments`, `# Returns`, `# Errors`, `# Example`
- **Module docs**: Use `//!` at top of `mod.rs` files

### Testing
- **Every function has tests**: In `tests/` subdirectory
- **Test file naming**: `function_name.test_specific_behavior.rs`
- **Inline tests**: Each `methods/`, `constructors/`, `traits/` file has `#[cfg(test)] mod tests`

### Error Handling
- **thiserror for libraries**: Use for namecheap-api crate
- **anyhow for applications**: Use for main lazydomain crate
- **Never unwrap() in production**: Only in tests
- **Document errors**: All errors in `# Errors` section

## Benefits

1. **Standard Convention**: Follows Rust community best practices AND project standards
2. **Cleaner Root**: Root directory only contains workspace config
3. **Easier Navigation**: All code under `crates/`
4. **Future Growth**: Easy to add:
   - `crates/rdap-client` - Extracted RDAP logic
   - `crates/whois-client` - WHOIS fallback
   - `crates/shared-types` - Shared types between crates
   - `crates/cli` - Separate CLI tool
5. **Better IDE Support**: Tools understand this pattern better
6. **Workspace Features**: Full Cargo workspace optimizations

## Risks & Mitigation

| Risk | Impact | Likelihood | Mitigation |
|------|--------|------------|-----------|
| Breaking imports | High | Low | Use `git mv`, test thoroughly |
| Just commands fail | Medium | Medium | Update all paths, test each command |
| Documentation outdated | Low | High | Update all docs in same PR |
| Git history lost | Medium | Low | Use `git mv` to preserve history |

## Success Criteria

### Workspace Structure
- ✅ All code is under `crates/` directory
- ✅ `cargo build` succeeds from workspace root
- ✅ `cargo test` succeeds (all tests pass, may be more than 27)
- ✅ `cargo run -p lazydomain` launches TUI
- ✅ All `just` commands work correctly
- ✅ Git history is preserved (check with `git log --follow`)
- ✅ No hardcoded paths remain

### Code Quality
- ✅ One item per file (no multi-function files)
- ✅ All structs use directory structure (`methods/`, `constructors/`, `traits/`)
- ✅ `main.rs` is minimal (only `main()` and imports)
- ✅ All public items have documentation
- ✅ All functions have tests
- ✅ `cargo clippy --workspace` has no warnings
- ✅ `cargo doc --workspace` builds successfully
- ✅ Proper error handling (`thiserror` in libs, `anyhow` in apps)
- ✅ Documentation is updated

## Rollback Plan

If something goes wrong:
```bash
# Revert all changes
git reset --hard HEAD

# Or revert specific commit
git revert <commit-hash>

# Or checkout previous state
git checkout main
git branch -D refactor/crates-structure
```

## Timeline

- **Estimated time**: 2-3 hours (increased due to code standards refactoring)
- **Phase 1** (Prep): 5 min
- **Phase 2** (Move files): 10 min
- **Phase 3** (Update Cargo): 10 min
- **Phase 4** (Update Just): 15 min
- **Phase 5** (Update Docs): 10 min
- **Phase 6** (Refactor Code): 60-90 min
- **Phase 7** (Testing): 10 min

## Related Tasks

- **TASK_001**: Create Namecheap API Client Crate (✅ completed)
- **TASK_002**: DNS Verification Fallback & Loading Animation Fix (✅ completed)
- **TASK_003**: Add Search Cache (📋 planned)
- **Future**: Extract RDAP client to separate crate
- **Future**: Add WHOIS client crate
- **Future**: Create shared types crate

## Notes

- This is a pure refactoring task - no new features
- All functionality must work exactly the same
- Use `git mv` to preserve file history
- Test thoroughly before committing
- Consider doing this on a feature branch first
