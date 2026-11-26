# Privacy and biometric data

Keyro GUI works with face captures and trained face models. These are sensitive personal data.

## Local processing

The GUI does not include a network client, analytics SDK, telemetry collector, or cloud upload path. Camera preview frames are passed from GStreamer to a bounded in-memory queue and rendered locally.

Enrollment captures are written to a temporary directory so that the Keyro CLI can train the model. The wizard removes that directory after successful enrollment and when it is closed normally. A system crash or forced process termination may leave temporary files behind; users should inspect and remove stale directories named with the keyro-enroll prefix in the system temporary directory.

## Model storage

The Keyro CLI controls the permanent model location and format. The GUI does not read model contents directly. The installed backend in this project uses the Keyro/Howdy-compatible system model directory; consult the backend configuration and documentation before changing its storage path or permissions.

## Permissions

The desktop application should not be launched as root. PolicyKit is used for operations that need system-level write access. Camera access is controlled by normal Linux device permissions.

## User responsibilities

- Enroll only people who have knowingly agreed to it.
- Protect access to the local account and model directory.
- Do not publish face captures, trained models, or unredacted diagnostic output.
- Remove models when they are no longer needed.
- Do not treat face authentication as the only security control for sensitive systems.
