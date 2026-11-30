# SigmaOS-arch-wiki

SigmaOS arch-wiki component - Arch wiki documentation management.

## Features

- Wiki page management with category organization
- Page content storage with timestamps
- Category-based page listing
- JSON persistence at `$XDG_STATE_HOME/sigmaos/arch-wiki.json`

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## CLI Usage

```sh
sigmaos-arch-wiki add <title> <category> <content>
sigmaos-arch-wiki get <title>
sigmaos-arch-wiki list-category <category>
sigmaos-arch-wiki save
sigmaos-arch-wiki load
```

## License

GPL-3.0-or-later
