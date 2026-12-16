#!/bin/sh
# Serves the site at http://127.0.0.1:1111 and rebuilds it when files change.
# Stop it with Ctrl+C, or from anywhere with: docker stop goroji-serve
cd "$(dirname "$0")"
# Replace a dev server left running from an earlier session.
docker rm -f goroji-serve >/dev/null 2>&1
DOCKER_ARGS="-it --name goroji-serve -p 127.0.0.1:1111:1111" exec ./build.sh run -q -- serve --bind 0.0.0.0
