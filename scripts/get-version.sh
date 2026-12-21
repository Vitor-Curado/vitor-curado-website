#!/usr/bin/env bash

set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

cd "$ROOT_DIR"

cargo metadata --no-deps --format-version 1 \
    | jq -r '.packages[] | select(.name == "buildhaven") | .version'
