# rust_echo

Simple echo server in Rust built with [Loco.rs](https://loco.rs/) (lightweight, no-database mode).

Echoes whatever HTTP request you send it back as JSON with method, path, query params, headers, raw body, and parsed JSON body (or `null`).

## Usage

```bash
# Start the server (defaults to 0.0.0.0:8080; override with PORT / BINDING)
cargo run -- start

# Inspect registered routes
cargo run -- routes

# Run tests
cargo test
```

Loco's default monitoring endpoints (`/_ping`, `/_health`, `/_readiness`) are enabled alongside the catch-all echo routes (`/` and `/{*rest}`).
