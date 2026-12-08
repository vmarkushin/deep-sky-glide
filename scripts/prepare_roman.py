#!/usr/bin/env python3
"""Download NASA's full-resolution Roman JPEGs and prepare TIFFs for Deep Sky Glide."""

import argparse
import json
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory


NASA = "https://assets.science.nasa.gov/content/dam/science/missions/rst/releases/2026/12"
IMAGES = {
    "carina": (
        "Carina",
        "STScI-01M9127D0NP9VQR3GVYXKY7AYM.jpg/jcr:content/renditions/100.jpg",
        1_297_639_773,
    ),
    "orion": (
        "Orion",
        "STScI-01M912197P56F57W76FA1F75HH.jpg/jcr:content/renditions/100.jpeg",
        197_178_216,
    ),
}


def check_download(path, expected_size):
    if path.stat().st_size != expected_size:
        raise ValueError(f"{path.name} is not the expected NASA download ({expected_size:,} bytes).")


def prepare(image, directory, quality):
    name, rendition, expected_size = IMAGES[image]
    source = directory / f"{name}-NASA-100.jpg"
    output = directory / f"{name}-full-jpeg{quality}.tif"
    if output.is_file():
        print(f"Using existing TIFF {output}", flush=True)
        return output

    tiffcp = None
    compression = ["--compression", "jpeg", "--Q", str(quality)]
    if quality < 90:
        # Older libvips encodes low-quality JPEG tiles as YCbCr. The saver reads RGB tiles.
        options = subprocess.check_output(["vips", "tiffsave", "--help-operation"])
        if b"--rgbjpeg" in options:
            compression.append("--rgbjpeg")
        else:
            tiffcp = shutil.which("tiffcp")
            if tiffcp is None:
                raise RuntimeError("Quality below 90 requires libvips with --rgbjpeg or tiffcp from libtiff.")
            compression = ["--compression", "deflate"]

    with TemporaryDirectory(prefix=".roman-", dir=directory) as scratch:
        scratch = Path(scratch)
        if source.exists():
            check_download(source, expected_size)
            print(f"Using existing JPEG {source}", flush=True)
        else:
            partial = scratch / source.name
            print(f"Downloading {name} from NASA", flush=True)
            subprocess.run([
                "curl", "--fail", "--location", "--proto", "=https", "--retry", "3",
                "--connect-timeout", "20", "--output", str(partial), f"{NASA}/{rendition}",
            ], check=True)
            check_download(partial, expected_size)
            partial.replace(source)

        print(f"Preparing {output}", flush=True)
        prepared = scratch / output.name
        intermediate = scratch / "lossless.tif" if tiffcp else prepared
        subprocess.run([
            "vips", "tiffsave", str(source), str(intermediate), "--bigtiff",
            "--tile", "--tile-width", "512", "--tile-height", "512", "--pyramid",
            *compression,
        ], check=True)
        if tiffcp:
            subprocess.run([
                tiffcp, "-8", "-t", "-w", "512", "-l", "512", "-c", f"jpeg:r:{quality}",
                str(intermediate), str(prepared),
            ], check=True)
        prepared.replace(output)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", choices=[*IMAGES, "all"])
    parser.add_argument(
        "directory",
        nargs="?",
        type=Path,
        default=Path.home() / "Pictures" / "Deep Sky Glide",
        help="Directory for originals and TIFFs (default: ~/Pictures/Deep Sky Glide)",
    )
    parser.add_argument("--quality", type=int, default=90, help="JPEG quality from 0 to 100 (default 90)")
    args = parser.parse_args()
    if not 0 <= args.quality <= 100:
        parser.error("--quality must be between 0 and 100")
    quality = max(1, args.quality)
    if args.quality == 0:
        print("Using JPEG quality 1, the minimum supported by libvips.", flush=True)
    try:
        directory = args.directory.resolve()
        directory.mkdir(parents=True, exist_ok=True)
        images = IMAGES if args.image == "all" else [args.image]
        paths = [prepare(image, directory, quality).as_posix() for image in images]
    except ValueError as error:
        parser.exit(1, f"{error} Move the existing JPEG aside and retry.\n")
    except (OSError, RuntimeError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Could not prepare NASA images: {error}\n")
    print("\nPaste the following line into Deep Sky Glide settings and restart the app.")
    print(f"photos = {json.dumps(paths, ensure_ascii=False)}")


if __name__ == "__main__":
    main()
