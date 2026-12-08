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

In **Settings → Photos**, set **JPEG quality (%)** and click **Download from NASA**. Check the photos you want, review the resolution and JPEG download size, then click **Download Selected**. The catalog covers Roman’s first release, including the 50% JPEG of the Milky Way core and the Beta Carinae still. The app prepares tiled BigTIFFs with overview levels in the selected folder, or in **Pictures/Deep Sky Glide** when using a playlist. The displayed sizes cover the source JPEGs. Allow additional space for TIFFs and temporary files. **Stop Download** discards the current partial file and keeps completed files. Click **Save** to use the folder for playback.

The downloader requires Python 3, `curl`, and `vips` on your PATH. On macOS, it also looks in the usual Homebrew and MacPorts locations. On Windows, restart the app after changing PATH. These tools are needed only for downloading and converting, which you can also run from a source checkout. [Install libvips](https://www.libvips.org/install.html)

```sh
python3 scripts/prepare_roman.py all
```

The default download folder is `Pictures/Deep Sky Glide` in your home folder. Pass a different folder after `all` to override it. On Windows in PowerShell, use `py scripts/prepare_roman.py all`. Use a photo ID such as `carina` or `beta-carinae` in place of `all` to prepare just one image, or repeat `--select PHOTO` with `all` to choose several. Rerunning the command reuses existing TIFFs and complete JPEG downloads in the chosen folder.

Set `--quality` to an integer from 0 to 100. The default is 90. A value of 0 uses quality 1, the minimum supported by libvips. TIFF filenames include the JPEG quality, so changing it creates a separate TIFF and reuses the downloaded JPEG. For example, `python3 scripts/prepare_roman.py orion "$HOME/Pictures/Roman" --quality 75` writes `Orion-full-jpeg75.tif`.

For quality below 90, use libvips with the `tiffsave --rgbjpeg` option or install `tiffcp` from [libtiff](https://libtiff.gitlab.io/libtiff/). The helper uses `tiffcp` with older versions of libvips to preserve the RGB tile layout and may need several extra gigabytes of temporary space. Your original and the completed TIFF stay in the chosen folder.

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
