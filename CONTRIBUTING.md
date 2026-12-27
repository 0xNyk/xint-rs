# Contributing to xint-rs

Contributions are welcome. Keep changes focused and include evidence that matches their risk.

## Getting started

1. Fork and clone the repo.
2. Install a current stable Rust toolchain.
3. Run `cargo build --release` to build the binary.
4. Before opening a pull request, run the same checks as CI:
   - `cargo fmt --check`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test`

## Making changes

- Keep each pull request to one feature or fix.
- Match the existing code style and run `cargo fmt` before committing.
- Prefer local tests and fixtures. Never include API keys, tokens, or personal account data in issues, pull requests, or test fixtures.

## Reporting issues

- Include the command you ran, the error output, and your Rust version (`rustc --version`).
- Report unpatched vulnerabilities privately as described in [SECURITY.md](SECURITY.md), not in a public issue.

## License

By contributing, you agree that your contributions are licensed under the MIT License.
