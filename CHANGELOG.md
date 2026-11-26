# Changelog

Notable changes to Keyro GUI are documented here.

## 1.0.0

Initial public release preparation.

- Add native GTK4 desktop manager.
- Add GStreamer V4L2 camera preview.
- Add guided eight-pose enrollment wizard.
- Add enrolled-user listing and model removal.
- Add Keyro configuration viewer and camera test action.
- Add enable/disable controls.
- Move blocking CLI work to worker threads and marshal results back to the GTK main loop.
- Use PolicyKit for model and system-configuration mutations.
- Add CLI execution timeout and unit tests for parsing and username validation.
