#!/bin/sh
# Runs cargo inside the official Rust Docker image.
# Windows Smart App Control blocks locally built programs, so cargo can't run natively here.
# Usage: ./build.sh <cargo args>, e.g. ./build.sh run -- build
set -e
cd "$(dirname "$0")"
MSYS_NO_PATHCONV=1 exec docker run --rm --init ${DOCKER_ARGS:-} \
  -v "$(pwd -W 2>/dev/null || pwd):/site" -w /site \
  -v goroji-cargo:/usr/local/cargo/registry \
  -v goroji-target:/target -e CARGO_TARGET_DIR=/target \
  rust:1 cargo "$@"
