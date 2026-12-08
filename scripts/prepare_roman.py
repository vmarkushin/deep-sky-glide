#!/usr/bin/env python3
"""Download NASA's full-resolution Roman JPEGs and prepare TIFFs for Deep Sky Glide."""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from threading import Event, Thread


NASA = "https://assets.science.nasa.gov/content/dam/science/missions/rst"


def check_download(path, expected_size):
    if path.stat().st_size != expected_size:
        raise ValueError(f"{path.name} is not the expected NASA download ({expected_size:,} bytes).")


def run(command, stopped, progress=None):
    if stopped is None:
        subprocess.run(command, check=True)
        return
    if stopped.is_set():
        raise InterruptedError("Download stopped.")
    if shutil.which(command[0]) is None:
        tool = "libvips (vips)" if command[0] == "vips" else command[0]
        raise RuntimeError(f"Install {tool} and make it available on PATH.")
    with subprocess.Popen(command, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0)) as process:
        while not stopped.wait(0.3):
            if process.poll() is not None:
                if process.returncode:
                    raise subprocess.CalledProcessError(process.returncode, command)
                return
            if progress:
                progress()
        if process.poll() is None:
            process.kill()
        raise InterruptedError("Download stopped.")


def prepare(image, directory, quality, stopped=None):
    def report(message):
        print(f"STATUS {message}" if stopped is not None else message, flush=True)

    if stopped is not None and stopped.is_set():
        raise InterruptedError("Download stopped.")
    name, rendition, expected_size = (image[key] for key in ("title", "rendition", "bytes"))
    stem, scale = image["stem"], image.get("scale", "100")
    source = directory / f"{stem}-NASA-{scale}.jpg"
    label = {"100": "full", "50": "res50"}.get(scale, scale)
    output = directory / f"{stem}-{label}-jpeg{quality}.tif"
    if output.is_file():
        report(f"Using existing TIFF for {name}")
        return output

    tiffcp = None
    compression = ["--compression", "jpeg", "--Q", str(quality)]
    if shutil.which("vips") is None:
        raise RuntimeError("Install libvips (vips) and make it available on PATH.")
    if quality < 90:
        # Older libvips encodes low-quality JPEG tiles as YCbCr. The saver reads RGB tiles.
        options = subprocess.check_output(
            ["vips", "tiffsave", "--help-operation"],
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        )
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
            report(f"Using existing JPEG for {name}")
        else:
            partial = scratch / source.name
            report(f"Downloading {name} from NASA")
            last_percent = -1

            def report_download():
                nonlocal last_percent
                if partial.exists():
                    percent = min(100, (100 * partial.stat().st_size) // expected_size)
                    if percent != last_percent:
                        last_percent = percent
                        report(f"Downloading {name} from NASA ({percent}%)")

            run([
                "curl", "--fail", "--location", "--proto", "=https", "--retry", "3",
                *(["--silent", "--show-error"] if stopped is not None else []),
                "--speed-time", "60", "--speed-limit", "1024",
                "--connect-timeout", "20", "--output", str(partial), f"{NASA}/{rendition}",
            ], stopped, report_download)
            check_download(partial, expected_size)
            partial.replace(source)

        report(f"Preparing tiled TIFF for {name}…")
        prepared = scratch / output.name
        intermediate = scratch / "lossless.tif" if tiffcp else prepared
        run([
            "vips", "tiffsave", str(source), str(intermediate), "--bigtiff",
            "--tile", "--tile-width", "512", "--tile-height", "512", "--pyramid",
            *compression,
        ], stopped)
        if tiffcp:
            run([
                tiffcp, "-8", "-t", "-w", "512", "-l", "512", "-c", f"jpeg:r:{quality}",
                str(intermediate), str(prepared),
            ], stopped)
        prepared.replace(output)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", help="Photo ID or 'all'")
    parser.add_argument(
        "directory",
        nargs="?",
        type=Path,
        default=Path.home() / "Pictures" / "Deep Sky Glide",
        help="Directory for originals and TIFFs (default: ~/Pictures/Deep Sky Glide)",
    )
    parser.add_argument("--quality", type=int, default=90, help="JPEG quality from 0 to 100 (default 90)")
    parser.add_argument("--app", action="store_true", help=argparse.SUPPRESS)
    parser.add_argument("--catalog", help=argparse.SUPPRESS)
    parser.add_argument("--select", action="append", metavar="PHOTO", help="Download only this photo when using 'all'; repeat to select several")
    args = parser.parse_args()
    catalog = json.loads(args.catalog or Path(__file__).with_name("roman_photos.json").read_text(encoding="utf-8"))
    images = {photo["id"]: photo for photo in catalog}
    selected = list(dict.fromkeys(args.select)) if args.select else list(images) if args.image == "all" else [args.image]
    for image in selected:
        if image not in images:
            parser.error(f"Unknown photo {image!r}. Choose from: {', '.join(images)}")
    if not 0 <= args.quality <= 100:
        parser.error("--quality must be between 0 and 100")
    quality = max(1, args.quality)
    if args.quality == 0:
        print("Using JPEG quality 1, the minimum supported by libvips.", flush=True)
    try:
        stopped = None
        if args.app:
            stopped = Event()

            def watch_parent():
                os.read(sys.stdin.fileno(), 1)
                stopped.set()

            Thread(target=watch_parent, daemon=True).start()
        directory = args.directory.resolve()
        directory.mkdir(parents=True, exist_ok=True)
        paths = [prepare(images[image], directory, quality, stopped).as_posix() for image in selected]
    except InterruptedError as error:
        parser.exit(1, f"{error}\n")
    except ValueError as error:
        parser.exit(1, f"{error} Move the existing JPEG aside and retry.\n")
    except subprocess.CalledProcessError as error:
        parser.exit(1, f"{Path(error.cmd[0]).name} failed (exit code {error.returncode}).\n")
    except (OSError, RuntimeError) as error:
        parser.exit(1, f"Could not prepare NASA images: {error}\n")
    if not args.app:
        print("\nPrepared TIFFs. Choose this folder in Deep Sky Glide settings.")
        print(f"photos = {json.dumps(paths, ensure_ascii=False)}")


if __name__ == "__main__":
    main()
