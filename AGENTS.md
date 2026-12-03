# AGENTS.md — SigmaOS-wiki-client

Machine-readable rules for AI agents working in this repository.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- Single `main` branch; feature branches only for work needing tests,
  merged after tests pass.
- No `unsafe` code (crate has `#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Docs live in the GitHub Wiki; keep `docs/` minimal staging content.
- Follow SOLID, DRY, KISS, YAGNI; fail-fast errors; secure defaults.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.

## Current Working & Connection Status

**Status**: Stable and operational
**Purpose**: SigmaOS wiki documentation management for system documentation
**Interconnects with**:
- SigmaOS-sigmaos-news (news article linking)
- SigmaOS-help (inline help system)
- SigmaOS-man-pages (man page generation)
- SigmaOS-documentation-generator (doc building)

## AI Agent Rules for Future Development

1. **Architecture**: Maintain page-first design with category organization
2. **Testing**: Add integration tests with markdown rendering
3. **Performance**: Optimize for large wiki databases (10k+ pages)
4. **Security**: Validate page content to prevent XSS in rendered output
5. **Interconnectivity**: Integrate with SigmaOS-man-pages for auto-generation

## Inspiration from Open Source Components

Architecture inspired by:
- SigmaOS Wiki (documentation system)
- Debian Wiki (category-based organization)
- Gentoo Wiki (category tree structure)
