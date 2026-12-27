# Roadmap

## Phase 1: MVP (implemented)

- Rust server with the frontend included in the binary.
- Access through the local IP with a PIN.
- Multiple upload with a picker or drag and drop; download from any device.
- Progress, speed and status in real time.
- Cleanup of interrupted transfers.
- Manual deletion with confirmation, and automatic deletion by age.
- Isolated execution with Docker.

## Phase 2: daily experience

- QR code in the terminal and in the desktop interface.
- Panel of connected devices (the session already has an identity and a name).
- Retrying an upload.
- Warning when closing the tab with uploads in progress.
- Validation on several Android models.

## Phase 3: robustness

- Resumable downloads (`Range`) and resumable chunked uploads.
- Integrity verification.
- Sharing files from the computer without copying them.
- Continuous integration and binaries for Windows, Linux and macOS.

## Phase 4: optional

- Local HTTPS.
- Manual device approval and sending to a specific device.
- mDNS discovery, ZIP download and a desktop wrapper (Tauri).
