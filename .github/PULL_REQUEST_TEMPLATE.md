## Summary

Describe the change and the user-facing reason for it.

## Validation

- [ ] cargo fmt --check
- [ ] cargo clippy --all-targets -- -D warnings
- [ ] cargo test --all-targets
- [ ] cargo build --release

## Privacy and permissions

- [ ] No face captures, trained model data, credentials, or personal information are included.
- [ ] GTK widgets are only accessed from the GTK main thread.
- [ ] Privileged operations use the existing PolicyKit boundary.
- [ ] Documentation is updated where behavior or permissions changed.
