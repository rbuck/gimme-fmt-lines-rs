#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

name="$(basename "$PWD")"
ref="${1:-HEAD}"

exec git archive --format=tar.gz \
    --prefix="${name}/" \
    --output="${name}.tgz" \
    "$ref"
