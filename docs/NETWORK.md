# Network, firewall and WSL2

The phone and the computer must be on the same Wi-Fi. Guest networks usually isolate devices from each other.

This page is about running **without Docker**. With Docker Desktop, see [DOCKER.md](DOCKER.md#phone-access).

## WSL2

By default WSL2 uses NAT: the `172.x.x.x` IP that Linux sees **cannot be reached from the phone**. Check the mode with:

```bash
wslinfo --networking-mode
```

### Option A: `mirrored` mode (recommended, Windows 11 22H2 or later)

1. In `C:\Users\<user>\.wslconfig`:

   ```ini
   [wsl2]
   networkingMode=mirrored
   ```

2. In PowerShell as administrator, allow the port into WSL:

   ```powershell
   New-NetFirewallHyperVRule -Name LocalFileTransfer -DisplayName "Local File Transfer" -Direction Inbound -VMCreatorId '{40E0AC32-46A5-438A-A0B2-2B479E8F2E90}' -Protocol TCP -LocalPorts 8787
   ```

3. Run `wsl --shutdown` (it closes every WSL session) and open the terminal again. The application will show the real network IP.

This mode can break existing `portproxy` redirections to the WSL IP.

### Option B: port redirection

In PowerShell as administrator, replacing the IP with the one shown by `hostname -I` in WSL (it changes after a restart):

```powershell
netsh interface portproxy add v4tov4 listenaddress=0.0.0.0 listenport=8787 connectaddress=<WSL-IP> connectport=8787
New-NetFirewallRule -DisplayName "Local File Transfer" -Direction Inbound -Protocol TCP -LocalPort 8787 -Action Allow -Profile Any -RemoteAddress LocalSubnet
```

`-Profile Any` is needed because Windows often classifies the Wi-Fi as public; `LocalSubnet` limits access to devices on your network.

On the phone, use the **Windows** IP (`ipconfig`). With this option the server sees every connection with the same IP: the source IP filter is no longer effective and a PIN lockout affects everyone at once.

To undo it:

```powershell
netsh interface portproxy delete v4tov4 listenaddress=0.0.0.0 listenport=8787
Remove-NetFirewallRule -DisplayName "Local File Transfer"
```

### Option C: build on Windows

With Rust, Node and pnpm installed on Windows, a native binary should need none of the above, only accepting the firewall prompt. This has not been tested yet.

## Android limitations

- If the screen locks or the browser goes to the background, Android may stop an upload. Keep the screen on with large files.
- Chrome may warn that the download is not secure because the connection is HTTP.
