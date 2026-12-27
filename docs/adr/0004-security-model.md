# ADR 0004: PIN, session and local HTTP

**Status**: accepted

**Context.** The Wi-Fi is not trusted, but the experience must be simple and require no installation on the phone.

**Decisions**

- *A PIN per start and a session cookie*, also for the computer. Trusting `localhost` would be unsafe: a port redirector makes remote clients look local.
- *Listen on `0.0.0.0` and filter by source IP*. Binding only to the detected IP fails when the network changes or with several interfaces. Anyone who prefers that can set `--host`.
- *HTTP*. A self-signed certificate produces an alarming warning on Android, and avoiding it requires installing a certificate authority.

**Consequences.** Anyone able to capture the Wi-Fi traffic can read files and steal the session. This is documented, and public networks are discouraged. HTTPS is left for phase 4 and could be enabled as an option without changing handlers or services.
