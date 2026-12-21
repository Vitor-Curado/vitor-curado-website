#!/usr/bin/env bash

set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

cd "$ROOT_DIR"

cargo metadata --no-deps --format-version 1 \
    | jq -er '.packages[] | select(.name == "vitor-curado-website") | .version'
