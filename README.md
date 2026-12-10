# Joke.RS

**Version:** v1.0.0

A fast, lightweight, and optimized joke API built with Rust and Axum. Joke.RS serves random jokes from multiple sources through a simple HTTP endpoint.

## Features

- Built with Rust, Axum, and Tokio
- Multiple random joke sources
- Configurable server port
- Plain-text API responses
- Minimal setup and dependencies

## Requirements

- Rust and Cargo

## Run

```bash
cargo run
```

The API runs on `http://localhost:3000` by default.

To use a custom port:

```bash
PORT=8080 cargo run
```

## API

### Get a Random Joke

```http
GET /gen
```

Example:

```bash
curl http://localhost:3000/gen
```

## Development

```bash
cargo build --release
```

---

Developed By [Fable Tech](https://fabletech.co)