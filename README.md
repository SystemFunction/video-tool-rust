<div align="center">

# Video Tool

**Download videos with yt-dlp and convert them with FFmpeg, in one small Windows app.**

[![Latest release](https://img.shields.io/github/v/release/SystemFunction/video-tool-rust?label=release&color=1f9aa8)](https://github.com/SystemFunction/video-tool-rust/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64-1f9aa8)](https://github.com/SystemFunction/video-tool-rust/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-1f9aa8)](LICENSE)

[**Download**](https://github.com/SystemFunction/video-tool-rust/releases/latest) ·
[Getting started](#getting-started) ·
[Features](#features) ·
[Changelog](CHANGELOG.md)

<img src="docs/screenshots/download.png" alt="Download tab with a queue of three videos, the second one running at 44 percent" width="860">

</div>

Video Tool is a single `.exe` written in Rust with [egui](https://github.com/emilk/egui).
It needs no installer, no Python and no browser engine. It fetches yt-dlp, FFmpeg
and Deno for you, checks them against their published checksums and tells you when
a newer version is out.

## Getting started

1. Download `video_tool.exe` from the
   [latest release](https://github.com/SystemFunction/video-tool-rust/releases/latest)
   and run it.
2. Open **Setup** and click **Install binaries** to get yt-dlp and FFmpeg.
   **Install Deno** as well if you download from YouTube, which needs a
   JavaScript runtime.
3. Paste a link in **Download**, pick a quality and click **Start download**.

> [!NOTE]
> The `.exe` is not code-signed, so Windows SmartScreen may warn you the first
> time. If your firewall blocks outgoing connections by default, allow
> `video_tool.exe` as well as `yt-dlp.exe`, `ffmpeg.exe` and `deno.exe` in
> `%USERPROFILE%\.video_tool_v3\bin`.

## Features

### Download

- **Quality presets** from 480p to 4K, best H.264 or best AV1, and audio only as
  MP3, WAV or Opus.
- **Queue** that works through any number of links one after another.
- **Playlists**, whole or just a range such as `1-10`, saved into their own folder.
- **Whole channels**: type `@name` and get every upload in the best quality. Run
  it again later and it only fetches what is new.
- **Douyin without cookies**, and **Bilibili** including bare `BV…` ids. Share
  texts copied from either app can be pasted as they are.
- **Everything else yt-dlp supports**: YouTube, TikTok, Instagram, X and
  [many more sites](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md).
- **Existing files** are never overwritten by surprise: choose between ask,
  auto-rename, overwrite and skip.
- **Advanced options**: SponsorBlock, subtitles, embedded thumbnail, metadata and
  chapters, speed limit, cookies from your browser or a `cookies.txt`, browser
  impersonation and PO tokens.

### Convert

<img src="docs/screenshots/convert.png" alt="Convert tab during an H.264 export, with source file details, trim fields and the live FFmpeg log" width="860">

| Category | Formats |
| --- | --- |
| Standard | H.264, H.265 / HEVC, AV1, VP9, stream copy |
| Editing | H.264 All-Intra, H.264 Editing, Vegas Sync Fix, ProRes 422, ProRes 422 HQ, DNxHR HQ |
| Delivery | YouTube (H.264 or AV1), Instagram / TikTok, stream copy |
| Audio | MP3 320 kbps, WAV |

- **Hardware encoding** for H.264, H.265 and AV1 with NVIDIA NVENC, AMD AMF or
  Intel QSV. *Auto* runs a short test encode to find out what your PC can do.
  The editing and most delivery presets always use the CPU.
- **Trim** to a section by entering a start and an end time.
- **Source details** (length, resolution, frame rate, codecs, size) before you
  start, and a size estimate when you set the bitrate yourself.
- **Colour metadata** (BT.709 / BT.2020) is carried over, including HDR sources.

### History

<img src="docs/screenshots/history.png" alt="History tab listing three downloads and one conversion" width="860">

Every finished download and conversion is listed with its preset. Play the file,
open its folder, copy the path or the link, or load the link back into the
Download tab.

### Setup

<img src="docs/screenshots/setup.png" alt="Setup tab showing the installed versions of yt-dlp, FFmpeg and Deno" width="860">

- **Version check on every start** for yt-dlp, FFmpeg and Deno. It only tells you;
  nothing is installed until you click.
- **yt-dlp channels**: stable, nightly or master.
- **App updates** are offered on start and installed from within the app. You can
  turn the check off.

### Light theme and languages

<img src="docs/screenshots/download-light.png" alt="Download tab in the light theme" width="860">

The interface comes in dark and light, in English, German and French, and scales
from 80 to 200 %. The window remembers its size.

### Keyboard shortcuts

| Keys | Action |
| --- | --- |
| `Ctrl` + `1` … `5` | Switch tabs |
| `Ctrl` + `Enter` | Start the download or conversion |
| `Esc` | Stop what is running |
| `Ctrl` + `+` / `-` | Change the interface size |

## Security

- yt-dlp, FFmpeg and Deno are downloaded over HTTPS only and checked against
  their published SHA-256 checksums. A file that cannot be verified is deleted.
- yt-dlp versions with a known, serious hole are refused. Outdated FFmpeg and
  Deno versions with known holes are marked in red.
- The tools run from the app's own folder, so a stray `yt-dlp.conf` or
  `ffmpeg.exe` next to the app is not picked up.

## Where your data is stored

Settings, history and the downloaded tools live in `%USERPROFILE%\.video_tool_v3`.
Delete that folder to reset the app. The earlier Python version of Video Tool uses
the same folder, so both share the installed tools.

## Build from source

You need [Rust](https://rustup.rs) 1.95 or newer.

```bash
git clone https://github.com/SystemFunction/video-tool-rust.git
cd video-tool-rust
cargo build --release
```

The result is `target/release/video_tool.exe`. Use `cargo run` while developing
and `cargo test` for the unit tests. Tests that download from real sites are
skipped by default; run them with `cargo test -- --ignored live_`.

<details>
<summary>Project layout</summary>

```
assets/icon.ico   window and .exe icon
build.rs          embeds the icon on Windows
docs/screenshots  images used in this README
src/
  main.rs         entry point and window setup
  app.rs          user interface, all five tabs
  download.rs     yt-dlp command line and download worker
  convert.rs      FFmpeg command line and conversion worker
  sites.rs        site recognition and link clean-up
  douyin.rs       Douyin lookup without cookies
  binaries.rs     installs and verifies yt-dlp, FFmpeg and Deno
  toolcheck.rs    looks up newest versions, knows unsafe ones
  update.rs       updates the app itself
  history.rs      list behind the History tab
  config.rs       settings stored as JSON
  i18n.rs         English, German and French texts
  consts.rs       constants and option tables
  emit.rs         messages from workers to the interface
  types.rs        shared types
  util.rs         small helpers
```

</details>

## Credits

Video Tool builds on [yt-dlp](https://github.com/yt-dlp/yt-dlp),
[FFmpeg](https://ffmpeg.org) with the Windows builds from
[FFmpeg-Builds](https://github.com/FFmpeg-Builds/FFmpeg-Builds) (formerly BtbN),
[Deno](https://deno.com) and [egui](https://github.com/emilk/egui).

The screenshots show *Big Buck Bunny*, *Cosmos Laundromat* and *Tears of Steel*,
© Blender Foundation, [CC BY](https://creativecommons.org/licenses/by/3.0/).

Please only download videos you have the right to download, and respect the terms
of the site they come from.

## License

[MIT](LICENSE)
