# Contributing

Thanks for helping improve `provefinch`.

## Development setup

```bash
git clone https://github.com/wioui/provefinch.git
cd provefinch
cargo test
cargo run -- new examples/CVE-2025-68613.toml --out /tmp/provefinch-demo
```

Keep your own case files outside this repository. This hook refuses to commit
them by mistake; turn it on once per clone:

```bash
git config core.hooksPath .githooks
```

The project targets Rust 1.85+ and uses the 2024 edition. `unsafe` is forbidden
in the crate.

## Checks before opening a PR

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

If your change affects generated output, update the checked-in example under
`examples/generated/` and mention the change in your PR.

## Guidelines

- Keep the tool deterministic and human-in-the-loop. Do not add automatic
  exploit generation or auto-publishing.
- Prefer small, dependency-light changes. New crates should be justified.
- Keep templates accessible and neutral: no hype, no unverified claims.
- Do not include real secrets, tokens, internal hostnames, or third-party PII in
  tests, fixtures, or documentation.
- Respect coordinated disclosure. Contributions must not contain zero-day
  details or materially destructive exploit chains.

## License

By contributing, you agree that your contributions are licensed under the
project's MIT license.
