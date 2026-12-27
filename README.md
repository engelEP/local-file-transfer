# Local File Transfer

Transfer files between your computer and any device on the same Wi-Fi, from the browser. No cables, no cloud and nothing to install on the phone.

## Docker (recommended)

Runs isolated, with the files in a volume that a single command deletes:

```bash
./start.sh
```

The script starts Docker if needed, detects the LAN address of the computer, prints the address and the PIN, and keeps showing the log. Stop it with `Ctrl+C`. Open the address on both devices, enter the PIN and send files.

See [docs/DOCKER.md](docs/DOCKER.md) for cleanup and phone access.

## Without Docker

Requirements:

- Rust 1.91 or later and a C linker. On Ubuntu or Debian:

  ```bash
  sudo apt install build-essential
  ```

- Node.js 22.13 or later and [pnpm](https://pnpm.io/installation) 10.

```bash
pnpm install
```

```bash
pnpm start
```

The `target/release/local-transfer` binary includes the web interface and can be copied and run on its own.

**Using WSL2?** By default its network cannot be reached from the phone: see [docs/NETWORK.md](docs/NETWORK.md).

## Options

| Argument | Variable | Default |
|---|---|---|
| `--port` | `LFT_PORT` | `8787` |
| `--host` | `LFT_HOST` | `0.0.0.0` |
| `--public-url` | `LFT_PUBLIC_URL` | Address shown at startup; detected automatically |
| `--data-dir` | `LFT_DATA_DIR` | `LocalFileTransfer` in Downloads or, if that does not exist, in the home folder |
| `--max-file-size-mib` | `LFT_MAX_FILE_SIZE_MIB` | `200` |
| `--retention-days` | `LFT_RETENTION_DAYS` | `30` (`0` never deletes) |
| `--pin` | `LFT_PIN` | Random at each start |

## File cleanup

Received files are deleted 30 days after being uploaded, both at startup and every hour while the application is running. **Move anything you want to keep to another folder.** Only files that the application received and you have not modified are deleted; the rest of the folder is left alone.

You can also delete a file from the page. Any device connected with the PIN can do so.

## Development

| Command | Action |
|---|---|
| `pnpm run dev` | Backend and Vite with hot reload at `http://localhost:5173` |
| `pnpm run check` | Formatting, linters, tests and web build |
| `pnpm run types` | Regenerates the TypeScript types from Rust |

## Security

Traffic travels over **unencrypted** HTTP. The PIN prevents unauthorized access, but not someone capturing the Wi-Fi traffic: use it only on networks you trust. Details in [PROJECT_GUIDELINES.md](PROJECT_GUIDELINES.md#11-security).

## Documentation

[Project guidelines](PROJECT_GUIDELINES.md) · [Architecture](docs/ARCHITECTURE.md) · [API](docs/API.md) · [Roadmap](docs/ROADMAP.md) · [Network and WSL2](docs/NETWORK.md) · [Docker](docs/DOCKER.md) · [Decisions](docs/adr/)
