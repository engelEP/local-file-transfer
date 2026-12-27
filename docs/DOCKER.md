# Running with Docker

The application runs isolated and everything it receives stays in a Docker volume, not in your system folders. Building this way does not require Rust, Node or `build-essential`.

## Usage

```bash
./start.sh
```

Builds the image, runs the container in the foreground and shows the address, the PIN and the log of connections and transfers. `Ctrl+C` stops and removes the container; the files stay in the volume.

If the detected IP is not the right one, for example with a VPN, pass it:

```bash
./start.sh 192.168.1.20
```

To leave it in the background, restarting on its own, use `docker compose up -d --build` and read the PIN with `docker compose logs app`. The address it prints is `localhost` unless you set `LFT_PUBLIC_URL`.

The PIN changes at each start unless you define `LFT_PIN` in a `.env` file. That file also accepts `LFT_PUBLISHED_PORT`, `LFT_RETENTION_DAYS` and `LFT_MAX_FILE_SIZE_MIB`.

## Without Internet

Transfers only need the router, not an Internet connection. Building does need it, so when the build fails `start.sh` shows a warning and runs the last image. Do not delete the image (`--rmi local`) before going offline: it could not be created again.

Android may leave a Wi-Fi without Internet and switch to mobile data. Choose to stay connected, or turn mobile data off.

## Cleanup

| I want to | Command |
|---|---|
| Stop and keep the files | `Ctrl+C`, or `docker compose down` when it runs in the background |
| **Delete everything**: container, files and image | `docker compose down -v --rmi local` |

Deleting everything cannot be undone. First save what you want to keep, from the page or by copying it all to a folder:

```bash
docker cp local-file-transfer:/data ./received
```

(While `start.sh` is running; in the background, use `docker compose cp app:/data ./received`.)

Two things remain outside the project: the build cache, shared with your other projects (`docker builder prune` empties all of it), and the Docker Desktop virtual disk, which may not return the freed space to Windows immediately.

## Isolation

No root, no Linux capabilities, a read-only file system except `/data`, memory and process limits, and an image without a shell. The container can open outgoing connections, although the application makes none.

**The container protects your computer from the application; it does not decide who gets in.** Docker may present every connection with the same IP, so the local network filter is no longer effective and a PIN lockout affects everyone at once. Limit access with the firewall.

## Phone access

With Docker Desktop, Windows publishes the port directly: do not use the `portproxy` redirection from [NETWORK.md](NETWORK.md) and, if you created it for port 8787, remove it.

Docker Desktop usually has its own firewall rule (`com.docker.backend.exe`), so nothing else is needed. That rule accepts connections from any address: stop the container on public networks. If the rule is missing, allow the port in PowerShell as administrator:

```powershell
New-NetFirewallRule -DisplayName "Local File Transfer" -Direction Inbound -Protocol TCP -LocalPort 8787 -Action Allow -Profile Any -RemoteAddress LocalSubnet
```

Do not run `pnpm start` and the container on the same port at the same time.
