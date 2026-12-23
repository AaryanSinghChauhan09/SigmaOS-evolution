# SigmaOS-evolution

> Evolution email client integration for SigmaOS

Integration layer for the Evolution mail/calendar client: account
management, compose helpers, launch/status, and version reporting.

## Details

- **Kind:** binary + library (`SigmaOS-evolution`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-evolution <launch|status|version|accounts|compose>
sigmaos-evolution --help
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-element](https://github.com/AaryanSinghChauhan09/SigmaOS-element)
- [SigmaOS-mail-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-mail-manager)
