# Keyro GUI

[![CI](https://github.com/abdou-da0wew/keyro-gui/actions/workflows/ci.yml/badge.svg)](https://github.com/abdou-da0wew/keyro-gui/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-1.89%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![GTK](https://img.shields.io/badge/GTK-4-blue?logo=gtk)](https://www.gtk.org/)

A native GTK4 desktop manager for Keyro, a Linux face-authentication backend. The application provides camera preview, multi-pose enrollment, enrolled-user management, configuration viewing, and camera diagnostics.

Keyro GUI is a frontend for the Keyro CLI. It does not implement face recognition itself.

## Features

- Live V4L2 camera preview powered by GStreamer.
- Guided eight-pose face enrollment using the Keyro capture and training commands.
- List and remove locally enrolled face models.
- View the active Keyro configuration.
- Test the configured camera.
- Enable or disable Keyro through the backend.
- Run blocking CLI operations away from the GTK event loop.
- Request elevated permissions per operation through PolicyKit instead of running the whole desktop application as root.

## Requirements

- Linux with GTK 4.10 or newer.
- Rust 1.89 or newer.
- GStreamer 1.0, including the app and video plugins.
- A working Keyro CLI installation.
- A V4L2-compatible camera for preview and enrollment.
- A PolicyKit authentication agent for operations that modify system-owned model files or authentication settings.

### Ubuntu / Debian dependencies

~~~bash
sudo apt update
sudo apt install \
  build-essential \
  pkg-config \
  libgtk-4-dev \
  libgstreamer1.0-dev \
  libgstreamer-plugins-base1.0-dev \
  gstreamer1.0-tools \
  gstreamer1.0-plugins-good
~~~

Install the Keyro backend separately and ensure that its CLI is available in PATH. The GUI expects the command interface documented in [docs/cli-contract.md](docs/cli-contract.md).

For cameras that are not accessible to your user, add the user to the video group and sign in again:

~~~bash
sudo usermod -aG video "$USER"
~~~

## Build

~~~bash
git clone https://github.com/abdou-da0wew/keyro-gui.git
cd keyro-gui

cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --release
~~~

The optimized executable is created at:

~~~text
target/release/keyro-gui
~~~

Run it with the default Keyro executable lookup:

~~~bash
./target/release/keyro-gui
~~~

Or specify a non-standard Keyro installation:

~~~bash
KEYRO_BIN=/absolute/path/to/keyro ./target/release/keyro-gui
~~~

Do not run the GUI with sudo. The application uses PolicyKit for the small set of actions that need elevated permissions.

## How enrollment works

1. Open the Users page and choose Add face.
2. Enter the target Linux username.
3. Follow the eight on-screen pose instructions.
4. For each pose, the Keyro CLI captures one frame and verifies that exactly one face is present.
5. When all captures succeed, choose Train and save face model.
6. The backend trains and stores the model. Temporary capture files are removed after successful enrollment or when the wizard is closed normally.

The wizard does not upload face images. The GStreamer preview is held in memory, and capture/training is delegated to the local Keyro CLI.

## Architecture

~~~text
GTK4 application
├── Camera preview
│   └── GStreamer V4L2 source → appsink → bounded frame queue → GTK texture
├── Enrollment wizard
│   └── Keyro capture-frame → temporary pose images → Keyro enroll-dir
├── User manager
│   └── Keyro list / remove
├── Configuration viewer
│   └── Keyro config
└── Background task bridge
    └── Worker thread → result channel → GTK main-loop callback
~~~

See [docs/architecture.md](docs/architecture.md), [docs/privacy.md](docs/privacy.md), and [docs/cli-contract.md](docs/cli-contract.md).

## Project status

The project builds in release mode and includes automated checks for the username validator and CLI user-list parser. Camera behavior, PolicyKit prompts, and end-to-end enrollment still need validation on a real GNOME desktop with the Keyro backend and a compatible camera installed.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

## Security

Face data is sensitive. Please do not attach face captures, model files, or unredacted authentication logs to public issues. See [SECURITY.md](SECURITY.md) for reporting vulnerabilities.

## License

Released under the MIT License. See [LICENSE](LICENSE).
