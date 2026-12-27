# ADR 0001: shared space on the computer

**Status**: accepted

**Context.** Files must travel in both directions, and one of the ends is only a browser, which cannot accept connections.

**Alternatives**

- *Direct relay* between browsers: takes no disk space, but both must be active at the same time and an interruption means starting over.
- *WebRTC*: requires signaling and rebuilding the file in memory or with APIs that are not available over HTTP.
- *Shared space*: the server stores and the others download.

**Decision.** Shared space. It is the simplest model, tolerates disconnections and leaves files from the phone directly in a folder on the computer.

**Consequences.** Sending from the computer creates a copy in the receiving folder. Sharing by reference is left for phase 3.
