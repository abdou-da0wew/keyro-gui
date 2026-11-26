# Contributing

Thanks for helping improve Keyro GUI.

## Before opening an issue

Check existing issues first. For bug reports, include:

- Linux distribution and version.
- GTK and GStreamer versions.
- Rust version.
- Keyro CLI version.
- The action you performed and the exact error message.

Redact usernames, device serials, home-directory paths, and any other personal data. Never attach face images, biometric samples, or enrolled model files.

## Development setup

Install the native dependencies listed in the README, then clone the repository and build it:

~~~bash
cargo check
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --release
~~~

Set KEYRO_BIN to an absolute path when testing against a non-standard Keyro installation.

## Pull requests

- Keep changes focused and explain the user-facing impact.
- Preserve the rule that GTK objects are accessed only from the GTK main thread.
- Keep blocking CLI and filesystem work off the GTK main thread.
- Do not add telemetry or remote upload behavior for face data.
- Add tests for pure parsing and validation logic.
- Update documentation when commands, permissions, or data handling change.
- Run formatting, Clippy, tests, and a release build before submitting.

## Code style

Use rustfmt defaults. Prefer clear names, explicit error handling, and small modules. Avoid panics for normal runtime failures.
