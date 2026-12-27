#!/bin/sh
# Build the image, then run it in the foreground and show its log.
# Ctrl+C stops and removes the container. Received files stay in the volume.
set -eu

root=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
cd "$root"

usage() {
    cat <<'EOF'
Usage:
  ./start.sh                 Detect the LAN address of this computer
  ./start.sh 192.168.1.20    Use this address instead

Stop with Ctrl+C. To also delete every received file and the image:

  docker compose down -v --rmi local
EOF
}

case "${1:-}" in
    -h|--help)
        usage
        exit 0
        ;;
    -*)
        echo "Unknown option: $1" >&2
        usage >&2
        exit 1
        ;;
esac
if [ "$#" -gt 1 ]; then
    echo "Too many arguments." >&2
    usage >&2
    exit 1
fi

name=local-file-transfer
image=local-file-transfer
default_port=8787
docker_wait_seconds=60
powershell=/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe

# On WSL the phone needs the address of Windows, not the one Linux sees.
detect_lan_ip() {
    if [ -x "$powershell" ]; then
        "$powershell" -NoProfile -Command \
            '(Get-NetIPConfiguration | Where-Object { $_.IPv4DefaultGateway -and $_.NetAdapter.Status -eq "Up" } | Select-Object -First 1).IPv4Address.IPAddress' \
            2>/dev/null </dev/null | tr -d '\r' | head -n 1
    else
        ip -4 route get 192.0.2.1 2>/dev/null | sed -n 's/.* src \([0-9.]*\).*/\1/p'
    fi
}

if ! command -v docker >/dev/null 2>&1; then
    echo "docker was not found." >&2
    exit 1
fi
if ! docker info >/dev/null 2>&1; then
    echo "Starting Docker Desktop..."
    docker desktop start >/dev/null 2>&1 || true
    waited=0
    until docker info >/dev/null 2>&1; do
        if [ "$waited" -ge "$docker_wait_seconds" ]; then
            echo "Docker is not responding. Open it and try again." >&2
            exit 1
        fi
        sleep 1
        waited=$((waited + 1))
    done
fi

# Compose reads .env by itself; the port is also needed here to print the address.
port=${LFT_PUBLISHED_PORT:-}
if [ -z "$port" ] && [ -f .env ]; then
    port=$(sed -n 's/^LFT_PUBLISHED_PORT=//p' .env | tail -n 1 | tr -d "\r\"'")
fi
port=${port:-$default_port}

# Docker checks the base images online even when nothing changed, so without
# Internet the build fails. The last image still works.
if ! docker compose build; then
    if ! docker image inspect "$image" >/dev/null 2>&1; then
        echo "The build failed and there is no previous image. The first build needs Internet." >&2
        exit 1
    fi
    echo >&2
    echo "WARNING: the build failed. Running the last image, without your latest code changes." >&2
    echo "This is expected without Internet. Otherwise, check the error above." >&2
fi

# Remove a previous container, whether from this script or from "up -d".
docker rm -f "$name" >/dev/null 2>&1 || true
docker compose down >/dev/null 2>&1 || true

if curl -s -m 3 -o /dev/null "http://localhost:$port"; then
    echo "Port $port is already in use. Close the other application or set LFT_PUBLISHED_PORT." >&2
    exit 1
fi

lan_ip=${1:-$(detect_lan_ip)}
if [ -z "$lan_ip" ]; then
    echo "The LAN address was not detected. Pass it as an argument: ./start.sh 192.168.1.20" >&2
    exit 1
fi

echo
echo "  On this computer:     http://localhost:$port"
LFT_PUBLIC_URL="http://$lan_ip:$port"
export LFT_PUBLIC_URL
exec docker compose run --rm --service-ports --name "$name" app
