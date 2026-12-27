# API contract

The types are defined in Rust (`apps/server/src/domain`, `http`) and generated in `apps/web/src/types/generated` with `pnpm run types`.

| Method and route | Session | Description | Success |
|---|---|---|---|
| `POST /api/session` | No | Body `{ pin, deviceName }`. Creates the session and the cookie | `200 SessionInfo` |
| `GET /api/session` | Yes | Current session and limits | `200 SessionInfo` |
| `GET /api/events` | Yes | SSE stream of `ServerEvent`. The device counts as connected while it is open | `200` |
| `POST /api/files?transferId=<uuid>&name=<name>` | Yes | Body: file bytes. Requires a known length (`Content-Length`) | `201 SharedFile` |
| `DELETE /api/files/{id}` | Yes | Stops sharing the file and deletes it from disk | `204` |
| `GET /api/files/{id}/content` | Yes | Download as an attachment | `200` |

Any other route outside `/api` returns the web application.

## Events

Each SSE message contains JSON with a `type`:

- `snapshot`: `{ files, transfers, devices }`, replaces the whole state.
- `devicesChanged`: `{ devices }`, the full list of connected devices.
- `transferUpdated`: `{ transfer }`, inserts or updates.
- `fileAdded`: `{ file }`, inserts or updates.
- `fileRemoved`: `{ fileId }`, deleted manually or expired.

`Transfer.status` is `{ state: "active" }`, `{ state: "completed" }` or `{ state: "failed", reason }`.

## Errors

Format: `{ "code": string, "message": string }`.

| `code` | HTTP | Cause |
|---|---|---|
| `unauthorized` | 401 | No session or expired session |
| `invalidPin` | 401 | Incorrect PIN |
| `tooManyAttempts` | 429 | Temporary lockout of the IP |
| `forbiddenOrigin` | 403 | IP, `Host` or `Origin` not allowed |
| `invalidRequest` | 400 | Invalid parameters |
| `lengthRequired` | 411 | Unknown body length |
| `fileTooLarge` | 413 | Exceeds the configured limit |
| `duplicateTransfer` | 409 | `transferId` already used |
| `notFound` | 404 | The file or route does not exist |
| `interrupted` | 400 | The upload was cut or became idle |
| `storageFull` | 507 | No disk space left |
| `internal` | 500 | Unexpected error (details only in the log) |
