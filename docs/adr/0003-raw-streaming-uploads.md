# ADR 0003: one file per request, with a raw body

**Status**: accepted

**Context.** Files can be large, and progress, cancellation and errors are needed per file.

**Decision.** `POST` with the file bytes as the body and the metadata in the URL. The browser reads the `File` from disk. `Content-Length` allows rejecting by size before writing. With `multipart`, delimiters would have to be parsed and one failure would affect the whole batch.

**Consequences.** Uploads cannot be resumed: an interruption means repeating that file. A chunked protocol can be added as another route without changing `Storage`.
