# Architecture

## Upload

```mermaid
sequenceDiagram
  participant W as Browser
  participant H as http
  participant F as FileService
  participant S as Storage
  participant E as EventBus
  W->>H: POST /api/files?transferId&name (body = file)
  H->>H: network, Host, Origin, session
  H->>F: upload(request, stream)
  F->>S: create .partial/<uuid>
  loop each chunk
    F->>S: write
    F-->>E: progress (rate limited)
  end
  F->>S: publish under a unique name
  F-->>E: file added, transfer completed
  H-->>W: 201 SharedFile
```

If the client disconnects, the future is cancelled or the stream fails. In both cases `PartialFile` deletes the temporary file and `TransferHandle` marks the transfer as failed, because both implement `Drop`.

## Progress

The server counts the bytes of uploads **and** downloads and broadcasts them over SSE. Every device therefore sees the same thing, and downloads can use the browser's native manager. For a download, "completed" means that the server handed every byte to the network stack.

The client generates the identifier of each upload. This allows its local queue (waiting, rejected before starting) to be combined with the server state without duplicate rows.

## Synchronization

Connecting to `/api/events` returns a snapshot (`snapshot`) followed by changes. Changes are upserts and removals by `id`, so repeating them is harmless. If a slow client misses events, the server sends it another snapshot.

## Presence

A device is connected while it has at least one SSE stream open; several tabs count as one device. `ConnectionGuard` lives inside the stream and removes the device on `Drop`. Closing or reloading the page is noticed immediately, but a phone that loses the Wi-Fi without closing the connection may stay listed for several minutes, until the network gives up on it.

## State and persistence

Sessions and history live in memory and disappear on exit. Received files stay in the receiving folder, and `.received.json` remembers which ones they are: it is used to rebuild the list at startup and to delete expired files ([ADR 0005](adr/0005-retention.md)). Any other file in the folder is ignored.

## Connection limit

With HTTP/1.1, browsers open up to 6 connections per origin. SSE takes one and the queue uses at most 2, which leaves room for downloads.
