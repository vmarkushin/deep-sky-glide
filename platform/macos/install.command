#!/bin/bash
set -euo pipefail

directory="$(cd -- "$(dirname -- "$0")" && pwd)"
saver="$directory/Deep Sky Glide.saver"
if [[ ! -d "$saver/Contents" ]]; then
  printf 'Place this script next to Deep Sky Glide.saver.\n' >&2
  exit 1
fi

mkdir -p "$HOME/Pictures/Deep Sky Glide"
open "$saver"
