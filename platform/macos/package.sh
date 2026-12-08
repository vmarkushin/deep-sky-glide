#!/bin/bash
set -euo pipefail

if [[ $# -lt 3 || $# -gt 4 ]]; then
  printf 'Usage: %s OUTPUT_DIR ASSETS_DIR ARM64_STATIC_LIB [INTEL_STATIC_LIB]\n' "$0" >&2
  exit 2
fi
here="$(cd "$(dirname "$0")" && pwd)"
output="$1"
assets="$2"
saver="$output/Deep Sky Glide.saver"
preview="$output/Deep Sky Glide Preview.app"
mkdir -p "$saver/Contents/MacOS" "$saver/Contents/Resources/Assets" "$preview/Contents/MacOS"
cp "$here/Saver.plist" "$saver/Contents/Info.plist"
cp "$here/Preview.plist" "$preview/Contents/Info.plist"
cp "$assets/Carina.tif" "$assets/Orion.tif" "$saver/Contents/Resources/Assets/"
cp "$here/thumbnail.png" "$saver/Contents/Resources/"
install -m 755 "$here/install.command" "$output/Install Deep Sky Glide.command"

architectures=(-arch arm64)
library="$3"
if [[ $# = 4 ]]; then
  architectures+=(-arch x86_64)
  scratch="$(mktemp -d)"
  trap 'rm -f "$scratch/libdeep_sky_glide.a"; rmdir "$scratch"' EXIT
  library="$scratch/libdeep_sky_glide.a"
  lipo -create "$3" "$4" -output "$library"
fi
clang "${architectures[@]}" -mmacosx-version-min=13.0 -fobjc-arc -bundle -O2 "$here/Saver.m" "$here/Options.m" "$library" \
  -framework ScreenSaver -framework AppKit -framework Metal -framework QuartzCore -framework UniformTypeIdentifiers \
  -framework Security -framework IOKit -framework CoreGraphics -framework CoreFoundation \
  -framework Foundation -o "$saver/Contents/MacOS/DeepSkyGlide"
clang "${architectures[@]}" -mmacosx-version-min=13.0 -fobjc-arc -O2 "$here/Preview.m" \
  -framework ScreenSaver -framework AppKit -o "$preview/Contents/MacOS/DeepSkyGlidePreview"
codesign --force --sign - "$saver"
codesign --force --sign - "$preview"
codesign --verify --strict "$saver"
codesign --verify --strict "$preview"
