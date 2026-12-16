#!/bin/sh
# Serves the site at http://127.0.0.1:1111 and rebuilds it when files change.
cd "$(dirname "$0")"
DOCKER_ARGS="-it -p 127.0.0.1:1111:1111" exec ./build.sh run -q -- serve --bind 0.0.0.0
