#!/bin/sh
# Serves the site at http://127.0.0.1:1111 and rebuilds it when files change.
# Stop it with Ctrl+C, or from anywhere with: docker stop goroji-serve
#
#   ./serve.sh          only this computer can open it
#   ./serve.sh --lan    phones and other devices on the same Wi-Fi can open it too
cd "$(dirname "$0")"

publish="127.0.0.1:1111:1111"
base_url="http://127.0.0.1:1111"
if [ "$1" = "--lan" ]; then
  # This computer's address on the local network (the adapter with a default gateway).
  ip=$(powershell.exe -NoProfile -Command '(Get-NetIPConfiguration | Where-Object { $_.IPv4DefaultGateway -ne $null -and $_.NetAdapter.Status -eq "Up" } | Select-Object -First 1).IPv4Address.IPAddress' | tr -d '\r')
  if [ -z "$ip" ]; then
    echo "Couldn't find this computer's network address. Is it connected to Wi-Fi or Ethernet?" >&2
    exit 1
  fi
  publish="$ip:1111:1111"
  base_url="http://$ip:1111"
  echo "Open $base_url on your phone (same Wi-Fi as this computer)."
fi

# Replace a dev server left running from an earlier session.
docker rm -f goroji-serve >/dev/null 2>&1
DOCKER_ARGS="-it --name goroji-serve -p $publish" exec ./build.sh run -q -- serve --bind 0.0.0.0 --base-url "$base_url"
