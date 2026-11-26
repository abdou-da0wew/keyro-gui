# Architecture

Keyro GUI is a native GTK4 frontend. The Keyro CLI remains the source of truth for face capture, detection, model training, model storage, configuration, and authentication behavior.

## Modules

| Module | Responsibility |
| --- | --- |
| main.rs | GTK application lifecycle and active-window ownership |
| window.rs | Main window, camera page, user list, settings view, and status |
| camera_preview.rs | GStreamer V4L2 pipeline and GTK texture presentation |
| enroll_wizard.rs | Username validation, pose flow, temporary captures, and enrollment |
| commands.rs | Shell-free invocation of the Keyro CLI and PolicyKit |
| tasks.rs | Worker-thread execution and GTK main-loop completion callbacks |

## Threading

GTK widgets are created and updated on the GTK main thread. Blocking CLI commands run on worker threads. A standard channel returns the result; a GLib timeout callback polls that channel and applies the result on the main thread.

The camera appsink callback copies RGB frame bytes into a bounded, single-frame channel. A GLib callback drains the queue and constructs a GDK memory texture on the GTK main thread. Frames are dropped when the queue is full, preventing the preview from accumulating stale frames.

## Privilege boundary

The application itself should run as the logged-in desktop user. Read-only operations and camera capture run without elevation. Operations that write system-owned model files or change authentication state are invoked through PolicyKit.

## Backend boundary

The GUI intentionally does not duplicate Keyro recognition or enrollment logic. It calls the Keyro CLI contract described in [cli-contract.md](cli-contract.md). This keeps authentication behavior in one backend and makes the desktop application replaceable without changing stored models.
