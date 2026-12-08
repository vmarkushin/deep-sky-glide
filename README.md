# Deep Sky Glide

Offline astronomy screensaver. The camera keeps drifting while it zooms, curves away from the edges, and dissolves between the Carina and Orion nebulae. By default each photograph plays for 90 seconds followed by a 6-second dissolve. During the dissolve both cameras keep moving. The incoming photo is prepared before the dissolve starts.

## Download and install

Open the latest release and download the macOS or Windows archive under **Assets**. Extract the whole archive to a folder you can keep. The included Carina and Orion photos are ready to play, including offline. Linux users can follow the source build steps below. [GitHub Releases](https://github.com/vmarkushin/deep-sky-glide/releases/latest)

### macOS · Apple silicon and Intel

1. Download **DeepSkyGlide-macOS-universal.zip**. Double-click it in Finder to extract it.
2. Double-click **Deep Sky Glide Preview** to try it immediately. Keep the preview and **Deep Sky Glide.saver** together. Use **View → Enter Full Screen** for a full-screen preview.
3. To install it as your screensaver, open **Install Deep Sky Glide.command**, or double-click **Deep Sky Glide.saver** directly. Choose **Install for this user only** or **Install for all users** in the macOS installer.
4. Open **System Settings → Wallpaper → Screen Saver**, then choose **Deep Sky Glide** under **Custom**. Click **Options** to change playback or the photo folder. The search field in System Settings can also find **Screen Saver**.

Requires macOS 13 or later. This build has a local signature and has no Apple notarization. If macOS blocks an item you intentionally downloaded from this release, Apple documents how to approve that individual item in **Privacy & Security**. Macs managed by an organization may disallow that approval. [Apple’s guidance](https://support.apple.com/en-us/102445)

In the preview, press **N** for the next photo or **⌘,** for settings. The installer creates **Pictures → Deep Sky Glide** for any additional photos.

### Windows · 64-bit

1. Download **DeepSkyGlide-Windows-x64.zip**. Right-click it and choose **Extract All**. Keep **Deep Sky Glide.scr** and the **Assets** folder together at that location.
2. Right-click **Deep Sky Glide.scr** and choose **Install**. On Windows 11, open **Show more options** if **Install** is hidden.
3. In **Screen Saver Settings**, select **Deep Sky Glide**, choose a wait time, then click **Apply**. Click **Preview** to try fullscreen or **Settings** to change playback. To reopen this dialog later, search Start for **Change screen saver**.

Windows saves the path to the installed `.scr`. Run **Install** again if you move the folder. [Windows screensaver settings](https://support.microsoft.com/en-us/windows/experience/configure-a-screen-saver-in-windows)

### Linux · Build from source

1. Install Rust 1.88 or newer and a system linker. On Debian or Ubuntu, install the linker and build tools with `sudo apt install build-essential pkg-config`. [Install Rust](https://rustup.rs/)
2. Download and extract **Source code (zip)** from the release. Open a terminal in the extracted source folder and run `cargo build --release --locked`.
3. Download and extract the Windows archive to get the bundled photos. Copy its **Assets** folder into **target/release** beside **deep-sky-glide**. To use your own prepared TIFFs, open settings and choose their folder instead.
4. Run `./target/release/deep-sky-glide --preview`. Use `--saver` for full screen or `--settings` for settings. In the preview, press **S** for settings, **N** for the next photo, **Space** to pause, or **Esc** to close.

Playback uses your desktop’s graphics drivers. For automatic start on X11, add the absolute path to `deep-sky-glide` to the `programs` list in `~/.xscreensaver`, then choose it in XScreenSaver. On Wayland, run it fullscreen and use your compositor’s idle command if available. The desktop handles screen locking. [XScreenSaver configuration](https://man.archlinux.org/man/xscreensaver.1#CONFIGURATION)

## Settings

Open **Options** from the system screen saver settings on macOS or Windows. On Linux, run `./target/release/deep-sky-glide --settings`. Press **S** in the Windows or Linux preview to open the same settings window. Restart the Windows or Linux preview after saving.

| Setting | Default | Range or format |
| --- | --- | --- |
| `speed` | 0.75 | 0.25 to 2.0 |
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

Download **Source code (zip)** from the release and extract it. With Docker running, open a terminal in the resulting folder that contains `scripts`. Use Docker Desktop with Linux containers on Windows. The container installs the preparation tools and writes the JPEGs and TIFFs directly to the local photo folder. It runs separately from the settings panel. [Docker installation](https://docs.docker.com/get-started/get-docker/) · [Docker bind mounts](https://docs.docker.com/engine/storage/bind-mounts/)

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
