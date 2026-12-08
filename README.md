# Deep Sky Glide

Offline astronomy screensaver. The camera keeps drifting while it zooms, curves away from the edges, and dissolves between the Carina and Orion nebulae. By default each photograph plays for 90 seconds followed by a 6-second dissolve. During the dissolve both cameras keep moving. The incoming photo is prepared before the dissolve starts.

Download the macOS, Windows, or Linux package from [GitHub Releases](https://github.com/vmarkushin/deep-sky-glide/releases). Each package includes the two prepared TIFFs. On macOS they are inside `Deep Sky Glide.saver/Contents/Resources/Assets`.

## macOS

Keep **Deep Sky Glide Preview.app** and **Deep Sky Glide.saver** together. Open the preview app to watch immediately. Press **N** for the next photo or **⌘,** for settings.

To install the saver, open **Deep Sky Glide.saver** in Finder and follow System Settings, or copy it into your user Screen Savers directory `~/Library/Screen Savers/` and select Deep Sky Glide in System Settings. The package contains Apple silicon and Intel code and is locally signed. System Settings installation and an idle-triggered session still need checking on the target Mac.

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

Settings opens a TOML file in a text editor. Restart the preview or saver after editing.

| Setting | Default | Range or format |
| --- | --- | --- |
| `speed` | 1.0 | 0.25 to 2.0 |
| `photo_seconds` | 90.0 | 2 to 3600 seconds |
| `fade_seconds` | 6.0 | 0.5 to 30 seconds |
| `frames_per_second` | 60 | 24 to 120 |
| `photos` | Carina and Orion | List of tiled TIFFs in play order. Use absolute paths or paths relative to Assets. |

The decoder accepts tiled, top-left, interleaved RGB TIFFs with eight bits per channel. Decreasing-size TIFF pages act as detail levels. When the smallest overview fits in memory, it keeps the camera moving while detailed tiles load. Both included photos have an overview. The sources are NASA's [Carina Nebula Complex](https://science.nasa.gov/asset/roman/carina-nebula-complex/) and [Orion Nebula](https://science.nasa.gov/asset/roman/orion-nebula/). Image credit goes to NASA, STScI and Caltech/IPAC.

## Use full-resolution Roman images

1. Open **Downloads** on the NASA image page. Choose the **100%** JPEG for full pixel dimensions or **100% Cropped** for the cropped view at native scale. The cropped releases leave out much of the dark mosaic border. For an archival copy of the rendered color mosaic, choose **Full Res (For Print)** TIFF. The science products are available separately through MAST. [Roman first images](https://www.nasa.gov/news-release/nasa-releases-first-images-from-nancy-grace-roman-space-telescope/) · [Carina downloads](https://science.nasa.gov/asset/roman/carina-nebula-complex/) · [Orion downloads](https://science.nasa.gov/asset/roman/orion-nebula/) · [Roman science data](https://roman-docs.stsci.edu/data-handbook/accessing-wfi-data)

2. Convert the downloaded color JPEG once, keeping the source and output as separate files. Give the output a new name in a folder you own outside the app. The command keeps the source resolution and writes 512-pixel tiles with progressively smaller overview pages. Full-resolution output can take substantial disk space. [Install libvips](https://www.libvips.org/install.html)

   ```sh
   vips tiffsave "Orion-original.jpg" "Orion-full.tif" --bigtiff --tile --tile-width 512 --tile-height 512 --pyramid --compression deflate
   ```

   On Windows, use the full path to `vips.exe` if its directory is outside your PATH. Deep Sky Glide reads the prepared tiled, 8-bit RGB TIFF.

3. Open **Settings**, then replace the existing `photos` array with only the paths you want to show. Use an absolute path to each prepared TIFF. On macOS and Linux, for example

   ```toml
   photos = ["/path/to/astronomy/Orion-full.tif"]
   ```

   On Windows use a drive letter and forward slashes in the TOML string.

   ```toml
   photos = ["D:/Astronomy/Orion-full.tif"]
   ```

   Save and restart the preview or saver. The list plays in the order you enter and replaces the demo list. Leave the demo files where they are. Add `"Carina.tif"` or `"Orion.tif"` to the list whenever you want a bundled image back.

## Build from source

Run `cargo build --release --locked` and `cargo test --locked` with Rust 1.88 or newer. To run from Cargo, set `DEEP_SKY_GLIDE_ASSETS` to the Assets directory from a release. The Windows release builds the same executable and gives it the SCR extension. On macOS, build the static library and pass it and the asset directory to `platform/macos/package.sh`. Pass the Intel static library as the fourth argument to make a universal bundle.

Set `DEEP_SKY_GLIDE_DIAGNOSTICS=1` before launching the executable to log frame counts, callback gaps, skipped presentations, and use of the low-detail overview to standard error. Each summary covers about ten seconds. Gaps of 250 ms or longer also get a separate log entry.

The shared Rust code implements camera motion, TIFF decoding, detail selection, scheduling, configuration and GPU blending. Windows and Linux share the window driver. The macOS ScreenSaverView calls the same Rust player through a small native adapter.
