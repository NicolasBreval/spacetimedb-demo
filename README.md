# spacetimedb-demo

Simple data-oriented project example using SpacetimeDB.

## Architecture

- `docker-compose.yml`: starts a SpacetimeDB server at `http://localhost:3000`.
- `docker/spacetimedb/Dockerfile`: local server image.
- `server/spacetimedb`: SpacetimeDB Rust module.
- `server/spacetime.json` and `server/spacetime.local.json`: module and local database configuration.

## Requirements

- Docker + Docker Compose.
- SpacetimeDB CLI installed on your host (`spacetime`).
- Rust toolchain with `rustup`.
- Rust WASM target:

```bash
rustup target add wasm32-unknown-unknown
```

## Quick start

### 1) Start the SpacetimeDB server

From the repo root:

```bash
docker compose up -d --build
```

Verify it is running:

```bash
curl -i http://localhost:3000
```

Note: getting `404 Not Found` at `/` is normal; this port does not expose a web UI by default.

### 2) Publish the module to the local database

From `server/`:

```bash
spacetime publish --server http://localhost:3000
```

This command builds and publishes the module in `server/spacetimedb` to the database configured in `server/spacetime.local.json`.

### 3) Check that the database responds

From `server/`:

```bash
spacetime sql --server http://localhost:3000 "select * from sensor"
```

If there is no data yet, the query may return 0 rows, which is expected.

## Useful commands

View database logs:

```bash
spacetime logs --server http://localhost:3000 server-r2pk5
```

Describe schema:

```bash
spacetime describe --server http://localhost:3000 server-r2pk5
```

Stop the local environment:

```bash
docker compose down
```


