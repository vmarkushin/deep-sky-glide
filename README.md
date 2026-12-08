# Deep Sky Glide

Offline astronomy screensaver. The camera keeps drifting while it zooms, curves away from the edges, and dissolves between the Carina and Orion nebulae. By default each photograph plays for 90 seconds followed by a 6-second dissolve. During the dissolve both cameras keep moving. The incoming photo is prepared before the dissolve starts.

Download the macOS, Windows, or Linux package from [GitHub Releases](https://github.com/vmarkushin/deep-sky-glide/releases). Each package includes the two prepared TIFFs. On macOS they are inside `Deep Sky Glide.saver/Contents/Resources/Assets`.

## macOS

Keep **Deep Sky Glide Preview.app** and **Deep Sky Glide.saver** together. Open the preview app to watch immediately. Press **N** for the next photo or **⌘,** for settings.

Extract the macOS archive and open **Install Deep Sky Glide.command** next to the saver. The script creates `~/Pictures/Deep Sky Glide` for downloaded images and opens the saver in the standard macOS installer. Choose **Install for this user only** to use `~/Library/Screen Savers/` or **Install for all users** to use `/Library/Screen Savers/`. Then select **Deep Sky Glide** under **System Settings → Wallpaper → Screen Saver → Custom**. The package contains Apple silicon and Intel code and is locally signed.

Click **Options** to change playback and choose a photo folder or individual tiled TIFFs. The picker starts in `~/Pictures/Deep Sky Glide` when that folder exists. Changes apply to the preview when you save and to the screen saver the next time it starts.

## Windows

Extract the whole Windows archive. Keep the **Assets** folder next to **Deep Sky Glide.scr**. To install it, right-click the SCR file and choose **Install**, then select Deep Sky Glide in the Screen Saver Settings dialog. That dialog can call `/s` (fullscreen), `/p <HWND>` (embedded preview) and `/c` (settings). You can run the executable with `--preview` for a separate window. The package targets x64 Windows. Initial settings, fullscreen, and embedded preview were tested in a Windows Server virtual machine. Idle activation and performance on physical hardware still need testing. [Windows test run](https://github.com/vmarkushin/deep-sky-glide/actions/runs/48075769952)

## Linux

Extract the x86-64 archive on a system with glibc 2.36 or later. Keep **Assets** next to the executable.

- `./deep-sky-glide --preview` opens a window.
- `./deep-sky-glide --saver` opens a full-screen saver on each available display and exits on activity.
- `./deep-sky-glide --settings` opens the configuration.
- For XScreenSaver on X11, add the absolute path to `deep-sky-glide` to the `programs` list in your `~/.xscreensaver` configuration. XScreenSaver supplies the parent window.
- On Wayland, use `--saver` as a full-screen app. Pair it with an idle command for your compositor if it supports one. Your desktop still handles locking.

In the windowed preview, press **N** to change photo, **Space** to pause, or **Esc** to close. Linux was tested against an X11 desktop and an embedded XScreenSaver-style parent in Xvfb. Native Wayland was not exercised.

## Settings

Open **Options** from the system screen saver settings on macOS or Windows. On Linux, run `./deep-sky-glide --settings`. Press **S** in the Windows or Linux preview to open the same settings window. Restart the Windows or Linux preview after saving.

| Setting | Default | Range or format |
| --- | --- | --- |
| `speed` | 1.0 | 0.25 to 2.0 |
| `photo_seconds` | 90.0 | 2 to 3600 seconds |
| `fade_seconds` | 6.0 | 0.5 to 30 seconds |
| `frames_per_second` | 60 | Any positive whole number. Actual playback is limited by the display and rendering performance. |
| `photos` | Carina and Orion | List of tiled TIFFs in play order. Use absolute paths or paths relative to Assets. |
| `photo_folder` | Pictures/Deep Sky Glide when populated on first launch | Folder of tiled TIFFs. Playback reads them in filename order. |

The decoder accepts tiled, top-left, interleaved RGB TIFFs with eight bits per channel. Decreasing-size TIFF pages act as detail levels. When the smallest overview fits in memory, it keeps the camera moving while detailed tiles load. Both included photos have an overview. The sources are NASA's [Carina Nebula Complex](https://science.nasa.gov/asset/roman/carina-nebula-complex/) and [Orion Nebula](https://science.nasa.gov/asset/roman/orion-nebula/). Image credit goes to NASA, STScI and Caltech/IPAC.

## Use full-resolution Roman images

The packaged saver plays the included images and prepared tiled TIFFs without extra tools. To download and prepare more images, install the tools on your computer or run the preparation script in Docker. Both methods leave the original JPEGs and prepared TIFFs in your photo folder.

### Option 1 · Install the tools on your computer

The downloader uses Python 3, `curl` for downloads, and the `vips` command from libvips to create tiled TIFFs. Install them for your platform.

**macOS.** With Homebrew, run `brew install python vips`. macOS includes `curl`. The app also looks in the usual Homebrew and MacPorts paths. [Homebrew setup](https://brew.sh/) · [Homebrew vips package](https://formulae.brew.sh/formula/vips)

**Windows.** Install Python 3 and verify that `py -3` or `python` works. Download the x64 **web** ZIP for libvips, extract the entire archive, and add the directory containing `vips.exe` (usually `bin`) to your user `Path`. Windows includes `curl.exe`. Open a new terminal and restart Deep Sky Glide after changing `Path`. [Python installation](https://docs.python.org/3/using/windows.html) · [libvips for Windows](https://www.libvips.org/install.html#installing-the-windows-binary) · [curl on Windows](https://learn.microsoft.com/en-us/windows/curl/)

**Debian or Ubuntu.** Run `sudo apt update && sudo apt install python3 curl libvips-tools`. On other Linux distributions, install the equivalent packages that provide `python3`, `curl`, and `vips`. [Debian libvips package](https://packages.debian.org/bookworm/libvips-tools)

Check the installation with `python3 --version`, `curl --version`, and `vips --version`. On Windows use `py -3 --version` or `python --version`, and use `curl.exe --version`.

For JPEG quality below 90, the helper also needs either a libvips build with `vips tiffsave --help-operation` listing `--rgbjpeg`, or `tiffcp` from libtiff. Install `tiffcp` with `brew install libtiff` on macOS or `sudo apt install libtiff-tools` on Debian or Ubuntu. On Windows, if your libvips build lacks `--rgbjpeg`, use quality 90 or higher or run the Docker method below. The `tiffcp` fallback may use several extra gigabytes of temporary space. [libtiff tools](https://packages.debian.org/bookworm/libtiff-tools)

In **Settings → Photos**, set **JPEG quality (%)** and click **Download from NASA**. Check the photos you want and click **Download Selected**. The catalog covers Roman’s first release, including the 50% JPEG of the Milky Way core and the Beta Carinae still. The app uses the selected folder or **Pictures/Deep Sky Glide** when using a playlist. The displayed sizes cover the source JPEGs. Allow additional space for TIFFs and temporary files. **Stop Download** discards the current partial file and keeps completed files. Click **Save** to use the folder for playback.

You can also run the helper from a source checkout.

```sh
python3 scripts/prepare_roman.py all
```

The default download folder is `Pictures/Deep Sky Glide` in your home folder. Pass a different folder after `all` to override it. In Windows PowerShell, use `py -3` or `python` in place of `python3`. Use a photo ID such as `carina` or `beta-carinae` in place of `all` to prepare just one image, or repeat `--select PHOTO` with `all` to choose several. Rerunning the command reuses existing TIFFs and complete JPEG downloads in the chosen folder.

Set `--quality` to an integer from 0 to 100. The default is 90. A value of 0 uses quality 1, the minimum supported by libvips. TIFF filenames include the JPEG quality, so changing it creates a separate TIFF and reuses the downloaded JPEG. For example, `python3 scripts/prepare_roman.py orion "$HOME/Pictures/Roman" --quality 75` writes `Orion-full-jpeg75.tif`.

### Option 2 · Prepare photos in Docker

Run these commands from the Deep Sky Glide source directory with Docker running. Use Docker Desktop with Linux containers on Windows. The container installs the preparation tools and writes the JPEGs and TIFFs directly to the local photo folder. It runs separately from the settings panel. [Docker installation](https://docs.docker.com/get-started/get-docker/) · [Docker bind mounts](https://docs.docker.com/engine/storage/bind-mounts/)

**macOS and Linux**

```sh
photos="$HOME/Pictures/Deep Sky Glide"
mkdir -p "$photos"
docker run --rm \
  --mount "type=bind,src=$PWD,dst=/project,readonly" \
  --mount "type=bind,src=$photos,dst=/photos" \
  -e "LOCAL_UID=$(id -u)" -e "LOCAL_GID=$(id -g)" \
  debian:bookworm-slim sh -ec '
    apt-get update
    apt-get install -y --no-install-recommends python3 curl ca-certificates libvips-tools libtiff-tools util-linux
    exec setpriv --reuid="$LOCAL_UID" --regid="$LOCAL_GID" --clear-groups \
      python3 /project/scripts/prepare_roman.py "$@"
  ' sh beta-carinae /photos --quality 90
```

**Windows PowerShell**

```powershell
$photos = Join-Path $HOME 'Pictures\Deep Sky Glide'
New-Item -ItemType Directory -Force -Path $photos | Out-Null
docker run --rm `
  --mount "type=bind,src=$($PWD.Path),dst=/project,readonly" `
  --mount "type=bind,src=$photos,dst=/photos" `
  debian:bookworm-slim sh -ec '
    apt-get update
    apt-get install -y --no-install-recommends python3 curl ca-certificates libvips-tools libtiff-tools
    exec python3 /project/scripts/prepare_roman.py beta-carinae /photos --quality 90
  '
```

These examples download one small photo. Replace `beta-carinae` with another photo ID or `all`. After the command finishes, open **Settings → Photos**, choose the local photo folder, and click **Save**.

On the first launch, the saver uses TIFFs from your **Pictures/Deep Sky Glide** folder if it contains any. Otherwise it starts with the two demo photos. Choose a folder in settings to use its TIFFs, or use **Add Photos** to make an ordered playlist. **Use Demo Photos** restores the bundled pair.

### Prepare a JPEG manually

Open **Downloads** on the NASA image page and choose the **100%** JPEG for full resolution or **100% Cropped** to leave out much of the dark mosaic border. NASA also offers **Full Res (For Print)** TIFFs for archival use. The science products are available separately through MAST. [Carina downloads](https://science.nasa.gov/asset/roman/carina-nebula-complex/) · [Orion downloads](https://science.nasa.gov/asset/roman/orion-nebula/) · [Roman science data](https://roman-docs.stsci.edu/data-handbook/accessing-wfi-data)

```sh
vips tiffsave "Orion-original.jpg" "Orion-full-jpeg90.tif" --bigtiff --tile --tile-width 512 --tile-height 512 --pyramid --compression jpeg --Q 90
```

Use `--compression deflate` in place of `--compression jpeg --Q 90` to avoid further lossy compression. The result can be substantially larger. Use absolute paths in `photos`, such as `"/path/to/astronomy/Orion-full-jpeg90.tif"` on macOS or Linux and `"D:/Astronomy/Orion-full-jpeg90.tif"` on Windows.

## Build from source

Run `cargo build --release --locked` and `cargo test --locked` with Rust 1.88 or newer. To run from Cargo, set `DEEP_SKY_GLIDE_ASSETS` to the Assets directory from a release. The Windows release builds the same executable and gives it the SCR extension. On macOS, build the static library and pass it and the asset directory to `platform/macos/package.sh`. Pass the Intel static library as the fourth argument to make a universal bundle.

Set `DEEP_SKY_GLIDE_DIAGNOSTICS=1` before launching the executable to log frame counts, callback gaps, skipped presentations, and use of the low-detail overview to standard error. Each summary covers about ten seconds. Gaps of 250 ms or longer also get a separate log entry.

The shared Rust code implements camera motion, TIFF decoding, detail selection, scheduling, configuration and GPU blending. Windows and Linux share the window driver. The macOS ScreenSaverView calls the same Rust player through a small native adapter.
