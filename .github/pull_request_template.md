## Summary

<!-- What does this PR change and why? Link related issues (e.g. Fixes #123). -->

## Tested devices & platforms

<!-- e.g. Xiaomi 14 (Android 15 / HyperOS 2.0, USB), MuMu Player 12 (macOS App), CLI on Ubuntu 24.04 -->

## Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` passes (`export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"` on macOS)
- [ ] `cargo test --all-features -- --test-threads=8` passes (plus `cargo test` in `app/src-tauri` if touching the desktop app)
- [ ] Tested devices / OS / ROM / platforms are listed above (or N/A for docs-only changes)
- [ ] User-facing docs are updated and localized `docs/readme/README_*.md` pages are kept in sync (or noted as follow-up)
- [ ] No tokens, credentials, or unredacted personal data in code, tests, logs, or screenshots
