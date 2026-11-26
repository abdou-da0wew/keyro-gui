# Keyro CLI contract

Keyro GUI delegates backend work to an installed Keyro executable. Set KEYRO_BIN to an absolute executable path when it is not discoverable through PATH.

The GUI expects the following commands and arguments:

| Purpose | Invocation |
| --- | --- |
| Version | keyro version |
| List models | keyro list |
| Read configuration | keyro config |
| Test camera | keyro test |
| Capture a pose | keyro capture-frame --output PATH |
| Train a model | keyro enroll-dir --user USER --dir DIRECTORY |
| Remove a model | keyro remove --user USER |
| Disable Keyro | keyro disable |
| Enable Keyro | keyro disable --enable |

## Output expectations

- The version command returns a non-empty version string on stdout.
- The config command returns a JSON object. The GUI reads the disabled and device_path fields.
- The list command prints enrolled usernames as lines beginning with a hyphen and a space. An empty list may print an explanatory message without user entries.
- A successful capture command creates a non-empty image at the requested output path.
- Commands return a non-zero exit status when the operation fails.

## Privileges

The GUI invokes model enrollment, model removal, and enable/disable mutations through pkexec when it is not already running as root. Read-only commands and camera capture run as the desktop user.

The Keyro CLI must be installed and must enforce its own authentication and storage rules. The GUI does not attempt to bypass backend checks.
