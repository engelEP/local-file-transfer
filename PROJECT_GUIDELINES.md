# Local File Transfer: project guidelines

Permanent development guide. If the code and this document contradict each other, one of them is wrong: fix it in the same change.

Related documents: [architecture](docs/ARCHITECTURE.md) · [API contract](docs/API.md) · [roadmap](docs/ROADMAP.md) · [network and WSL2](docs/NETWORK.md) · [Docker](docs/DOCKER.md) · [decisions (ADR)](docs/adr/)

## 1. Description and goals

An application to transfer files between a computer and other devices (mainly Android phones) on the same local network. The computer runs a single binary and the other devices only need a browser.

Goals, by priority:

1. **Privacy**: not a single byte leaves the local network.
2. **Simplicity**: open a URL, enter a PIN and transfer.
3. **Reliability**: a file appears complete or not at all; failures are explained.
4. **Evolution**: add features without restructuring.

Out of scope: access from the Internet, user accounts and folder synchronization.

## 2. Technology stack

| Area | Choice | Reason | Rejected alternatives |
|---|---|---|---|
| HTTP | **Axum** | Typed extractors, Tower middleware, maintained by the Tokio team | Actix Web: similar performance, its own middleware ecosystem. Warp: less active |
| Runtime | **Tokio** | De facto standard; required by Axum | – |
| Real time | **SSE** | Only the server needs to emit; automatic reconnection in the browser ([ADR 0002](docs/adr/0002-sse.md)) | WebSocket: bidirectional, unnecessary here |
| Upload | **Raw HTTP body**, one file per request | Direct streaming; independent progress and failure ([ADR 0003](docs/adr/0003-raw-streaming-uploads.md)) | `multipart/form-data` |
| UI | **React + Vite + TypeScript** | Project requirement | – |
| Styles | **Tailwind CSS** and custom components | No runtime dependency; few components | MUI/Chakra: too heavy for this interface |
| State | **React hooks** and a small store for the queue | One screen and one source of truth on the server | Redux/Zustand: reconsider when several views share state |
| Shared types | **ts-rs** (tests only) | Rust defines the contract and TypeScript is generated | Writing them twice: they drift apart |
| Distribution | **rust-embed** | One binary with the frontend included | Static folder next to the binary |

TypeScript stays on 6.0 until `typescript-eslint` supports version 7.

## 3. General architecture

**Shared space** model: the computer is the central node. Any authorized device uploads files and any of them can download. "Sending to the phone" means uploading from the computer and downloading from the phone; the computer is not a special case in the code. Reasons in [ADR 0001](docs/adr/0001-shared-space.md).

```mermaid
flowchart LR
  A[PC browser] -->|HTTP| S
  B[Android browser] -->|HTTP| S
  S -->|SSE| A
  S -->|SSE| B
  subgraph S[Rust server]
    H[http] --> V[services] --> D[domain]
  end
  V --> F[(Receiving folder)]
```

Dependency rules:

- `http → services → domain`. Never the other way around.
- `domain` knows nothing about Axum, Tokio or the file system.
- `services` knows nothing about status codes, cookies or headers.
- In the frontend, `features → components, services, lib`. `services` and `lib` import neither React nor `features`.

## 4. Directory structure

```text
.
├── PROJECT_GUIDELINES.md
├── Cargo.toml               # Rust workspace
├── Dockerfile, compose.yaml # isolated execution
├── start.sh                 # builds and runs the container
├── package.json             # common commands
├── pnpm-workspace.yaml      # pnpm workspace
├── apps/
│   ├── server/
│   │   ├── src/
│   │   │   ├── main.rs      # startup and shutdown
│   │   │   ├── lib.rs       # crate modules
│   │   │   ├── config.rs    # options and defaults
│   │   │   ├── error.rs     # AppError
│   │   │   ├── net.rs       # local network addresses
│   │   │   ├── domain/      # pure types and rules
│   │   │   ├── services/    # use cases, state and files
│   │   │   └── http/        # routes, handlers, security and SSE
│   │   └── tests/           # integration against a real server
│   └── web/src/
│       ├── config/          # constants and texts
│       ├── types/generated/ # generated from Rust: do not edit
│       ├── services/        # HTTP, SSE and upload queue
│       ├── lib/             # pure functions
│       ├── components/ui/   # generic visual components
│       └── features/        # session, devices, transfers, files
└── docs/
```

Do not create `packages/*` or additional crates until a second real consumer exists.

## 5. Module responsibilities

| Module | Responsible for | Must not |
|---|---|---|
| `domain` | States, safe file names, events | Do I/O |
| `services/auth` | PIN, sessions, attempt limit | Know about cookies |
| `services/storage` | Partial files, publishing without overwriting | Know who uploads |
| `services/ledger` | Remembering what was received, even after a restart, and deleting expired files | Delete files it does not list |
| `services/transfers` | Progress, speed and history | Touch the disk |
| `services/files` | Orchestrating upload, download and deletion; catalog | Build HTTP responses |
| `services/presence` | Which devices are connected | Know about SSE or cookies |
| `services/events` | Broadcasting events | Know about SSE |
| `http` | Translating HTTP to service calls and back | Contain business rules |
| `web/services` | All communication with the backend | Import React |
| `web/features/*` | One use case: hooks and components | Call `fetch` directly |
| `web/components/ui` | Generic presentation | Know about transfers or sessions |

## 6. Rust conventions

- `cargo fmt` and `cargo clippy --all-targets -- -D warnings` without warnings.
- `unwrap()` and `expect()` are denied by lint in production and allowed in tests. `unsafe` is forbidden.
- Represent states with `enum`; do not use combinations of booleans or `String`.
- Release resources with `Drop` (partial files, transfers) so that cancelling a future is also covered.
- Do not hold a `std` `Mutex` lock across an `.await`.
- Always stream files. Never use `read_to_end` or a single `Bytes` for user content.
- Keep handlers short: extract, call a service and respond.
- Comment the *why*, not the *what*.

## 7. React and TypeScript conventions

- `strict` TypeScript. `any` is forbidden by lint; at the boundaries use `unknown` and validate.
- Functional components with an explicit `interface Props` and a single responsibility.
- Stateful logic goes in hooks (`useX`); pure logic in `lib/`; communication in `services/`.
- Visible texts live in `config/messages.ts`. No UI literals in components.
- Discriminated unions for states; every `switch` must be exhaustive.
- `memo`, `useMemo` and `useCallback` only for a measured problem or to stabilize effect dependencies.
- Accessibility: native elements, visible focus, `role="alert"` on errors and touch targets of at least 44 px.
- **Insecure context**: the app is served at `http://<IP>`, where the browser disables `crypto.randomUUID`, Clipboard, Service Workers and Wake Lock. They do work on `localhost`, so always test with the IP.

## 8. Error handling

- The backend has a single `AppError`. `http/error.rs` is the only place that turns it into a response: `{ "code": "...", "message": "..." }`.
- `code` is a stable enum generated for TypeScript. The frontend picks the visible text from `code`; `message` is for debugging.
- Internal errors are logged in full and answered with a generic message, without system paths.
- A transfer always ends in `completed`, or in `failed` with a reason. A cancelled future counts as `interrupted`.
- The frontend shows failures next to the affected transfer, not only in the console.

## 9. Constants and configuration

- Configurable by the user → `config.rs`. Precedence: argument, `LFT_*` variable, default.
- Technical constant used in one module → a named `const` at the top of that module.
- Frontend constants → `config/constants.ts`.
- Limits that affect both sides are reported by the server (`limits`); they are not duplicated.
- No secrets or `.env` files in Git.

## 10. Testing strategy

| Level | Tool | What it covers |
|---|---|---|
| Rust unit | `cargo test` | Names, PIN, lockout, progress, storage, retention |
| Rust integration | Real server on a random port + `reqwest` | Authorization, upload, download, deletion, interruptions, SSE |
| Web unit | Vitest | Reducer, formatting, upload queue |
| Contract | Types generated when the tests run | Drift between Rust and TypeScript |
| Manual | Real Android phone | File picker, downloads, screen lock |

Every bug fix includes a test that fails without it. The security rules in section 11 always have a test.

## 11. Security

Threat model: **other devices on the Wi-Fi may be hostile**, and so may web pages open on authorized devices.

| Risk | Measure |
|---|---|
| Unauthorized access | New 6-digit PIN at each start; session token with 244 random bits in an `HttpOnly`, `SameSite=Strict` cookie |
| Brute force | Temporary lockout per IP after several failures |
| Access from the Internet | Non-private source IPs are rejected |
| DNS rebinding | The `Host` header must be an IP or `localhost` |
| CSRF | `Origin` must match `Host` on operations that modify |
| Path traversal | The name is reduced to one safe component; downloads use a UUID, never a path |
| Overwriting | Atomic reservation with `create_new` and a ` (1)` suffix |
| Incomplete files | Written to `.partial/`, published when finished and cleaned up on failure and at startup |
| Deleting unrelated files | Cleanup only removes what is recorded as received and unmodified ([ADR 0005](docs/adr/0005-retention.md)) |
| Active content (HTML, SVG) | `Content-Disposition: attachment`, `nosniff` and a strict CSP |
| Resource exhaustion | Maximum file size, maximum idle time, bounded history |
| Exposing existing files | Only what is recorded as received and unmodified is shared; the rest of the folder is ignored |

**Accepted limitation**: traffic is unencrypted HTTP. Someone able to capture the Wi-Fi could read the files and the cookie. Do not use it on public networks. The reason and the path to HTTPS are in [ADR 0004](docs/adr/0004-security-model.md).

New routes are added to the protected router unless an ADR justifies otherwise.

## 12. Git and code organization

- Package manager: **pnpm** only. Do not use npm or yarn.
- The main branch, `main`, always works. Branches: `feat/…`, `fix/…`, `docs/…`.
- [Conventional Commits](https://www.conventionalcommits.org/): `feat(server): …`, `fix(web): …`.
- One change per commit and per PR. Refactors are separate from behavior changes.
- `Cargo.lock`, `pnpm-lock.yaml` and `types/generated/` are versioned.
- Before merging: `pnpm run check`.
- Everything in the repository is written in English: code, comments, documentation, scripts, terminal output and web interface.

## 13. Adding new features

1. Check that it is on the [roadmap](docs/ROADMAP.md) or add it.
2. If it changes an important decision (protocol, persistence, security, core dependency), write an ADR.
3. Define the types in `domain` first and update [API.md](docs/API.md).
4. Implement `services` with tests, then `http` with its integration test.
5. Run `pnpm run types` and build the UI in `features/<name>`.
6. Test from a phone using the IP.

Done means: `pnpm run check` passes, errors are visible to the user and the documentation is up to date.

## 14. Scalability and reuse principles

- **The simplest solution that meets the requirement.** Abstract on the second or third real use, not before.
- A single source of truth: the server for files and transfers; the client only owns its queue.
- Add dependencies when they save real complexity; note the reason in the PR.
- Introduce a `trait` when there are two implementations or a test requires it.
- Events and errors are enums: extending them makes the compiler point out what is missing.
