# SigmaOS-wiki-client

SigmaOS wiki-client component - SigmaOS wiki documentation management.

## Features

- Wiki page management with category organization
- Page content storage with timestamps
- Category-based page listing
- JSON persistence at `$XDG_STATE_HOME/sigmaos/wiki-client.json`

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## CLI Usage

```sh
sigmaos-wiki-client add <title> <category> <content>
sigmaos-wiki-client get <title>
sigmaos-wiki-client list-category <category>
sigmaos-wiki-client save
sigmaos-wiki-client load
```

## License

GPL-3.0-or-later
