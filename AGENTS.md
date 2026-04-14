# AGENTS.md

## Run Commands

```bash
cargo run            # API server on http://127.0.0.1:3000
cargo test          # Unit tests in src/music/*.rs (12 tests)
cargo test <name>   # Run single test by name
cargo check         # Type check
cargo build        # Release build
cargo clippy        # Lint
```

## Project Structure

- `src/main.rs` - Entry point, wires `api::routes::router()` with CORS
- `src/api/` - Axum routes and handlers
- `src/music/` - Music theory: `note.rs`, `triad.rs`, `fretboard.rs`
- `src/errors.rs` - Error types

## API Endpoint

- `GET /api/triad?root=C&type=major` - Returns triad notes and fretboard positions
- Valid `root`: A-G (with optional #/b)
- Valid `type`: major, minor, diminished, augmented

## Tech Stack

- Rust **edition 2024** (requires nightly toolchain)
- Axum 0.7, tokio, serde, tower-http (cors open for all origins), tracing

## Testing

Unit tests inline in `src/music/*.rs`. `axum-test` available for integration tests.
