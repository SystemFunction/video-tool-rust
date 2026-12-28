# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.1] - 2026-12-28

### Fixed

- Download progress is recognised again. yt-dlp swallowed the marker the app
  looked for, so every progress line piled up in the log and the status only
  showed a percentage. The log now keeps a single, updating line, and the
  status shows speed and remaining time. 0.3.0 claimed to have fixed the
  flooded log, but had not.

### Changed

- FFmpeg comes from the new address of the FFmpeg-Builds project (formerly
  BtbN), which moved to an organisation of its own on GitHub.
- New README with screenshots.

## [0.3.0] - 2026-12-22

### Security

- **19 published vulnerabilities in dependencies closed**, among them
  certificate validation (rustls-webpki, webpki-roots: CVE-2026-111943), TLS
  (rustls: CVE-2026-123609 to -123612), JSON parsing (serde_json) and ZIP
  handling (zip 8 -> 9).
- **yt-dlp before 2026.07.04 is refused** (was 2024.07.01). CVE-2026-50023
  bypasses the very fix the old limit relied on and again lets a website
  choose a dangerous file type.
- FFmpeg before 8.1.3 and Deno before 2.8.1 have known holes as well; the app
  now says so in red in the header and the Setup tab.

### Added

- **Version check on every start** for yt-dlp (in the selected channel),
  FFmpeg and Deno. It only reports, in the header and the Setup tab; nothing
  is installed without a click.
- **Douyin without cookies.** The video is looked up on Douyin's own share
  page, because yt-dlp's extractor insists on fresh cookies. With cookies
  selected yt-dlp is used as before.
- **Links in any shape**: share texts from the Douyin and Bilibili apps, short
  links, feed URLs with `modal_id`, bare `BV...` ids and addresses without
  `https://`. The recognised site is named below the URL field.
- Interface size (80-200 %) in the Setup tab, also with Ctrl and +/-.
- Chinese, Japanese and Korean titles are readable; the system font is loaded
  the first time one appears.

### Changed

- **The window fits large monitors.** It opens large enough to show
  everything, remembers its size, puts the settings side by side when there
  is room and gives the rest of the height to the log.
- An audio preset (MP3, WAV, Opus) is no longer remembered across restarts; the
  app then starts with best quality (H.264, MP4). Video presets still are.

### Fixed

- Hardware encoding on "Auto" picked NVENC on every PC, since it went by what
  FFmpeg was compiled with. A short test encode now finds out what works.
- The transfer curve of HDR sources was not read and so not preserved.

### Performance

- Downloads start sooner: the metadata fetched while checking the file name is
  reused instead of being fetched a second time.
- Progress output no longer floods the log, the memory and the redraws.
- The History tab checks its files in the background and only lays out what
  is visible; before, it asked the disk up to three times per entry and frame.
- Conversions start after one ffprobe run instead of three, and no longer
  detect the hardware encoder again each time.

## [0.2.7] - 2026-11-28

### Changed

- **New look.** Both themes now draw from one palette per theme (background,
  cards, borders, text, accent, success/warning/error), so the light theme no
  longer inherits colours picked for the dark one, such as light cyan title
  text and white text on the status chips. Every group of settings sits on a
  full-width card with a small uppercase title; each tab opens with a large
  title and a one-line description.
- The sidebar shows full-width tabs with an accent bar on the active one and
  a dot next to a tab whose job is running; the keyboard hint moved to its
  foot. The header shows the app name with a version badge, and the yt-dlp
  and FFmpeg chips carry a coloured status dot.
- The main action of each tab (Start download, Convert, Install binaries,
  Download & install) is a filled accent button. Toasts are cards with an
  icon, the log sits in a framed field, and progress bars use the accent
  colour. The Info tab lists its features as a table.
- Interface text in all three languages: real dashes, ellipses, arrows and
  quotation marks; sentence case for English labels; one name per thing
  (German: tab „Einrichtung“ and „Warteschlange“ everywhere; French: the
  Setup tab is always „Installation“); shorter cookies.txt message; German
  percentages with a space („45 %“).

### Fixed

- The tooltip of "Whole channel" showed a long run of spaces in mid-sentence.

## [0.2.6] - 2026-11-21

### Security

- **A `yt-dlp.conf` in the launch folder can no longer run commands.** yt-dlp
  reads a "home" configuration file from its current directory, and a config
  file may contain `--exec`. Every child process inherited the GUI's working
  directory - for the portable exe usually the Downloads folder, where any
  website can drop a file. Reproduced with the installed yt-dlp: a
  `yt-dlp.conf` holding `--exec` next to the launch point was executed on the
  next download. All child processes (yt-dlp, ffmpeg, ffprobe, Deno) now run
  in `~/.video_tool_v3` instead.
- **No more bare program names.** When a managed copy in `bin/` was missing,
  the app started `yt-dlp`, `ffmpeg`, `ffprobe`, `deno` or `node` by name -
  and Windows then also looks in the folder of the running exe, so an
  `ffmpeg.exe` saved into Downloads would have run. Tools are now found on
  PATH by the app itself and started by absolute path. `explorer` is started
  as `%SystemRoot%\explorer.exe`. yt-dlp is given `--ffmpeg-location` for the
  verified ffmpeg, `bin/` always comes first on its PATH, and the conversion
  worker now uses the same process setup as everything else.
- **yt-dlp releases before 2024.07.01 are refused.** They let a website pick
  any extension for the file they write, `.exe` and `.dll` included
  (CVE-2024-38519) - into the folder the exe is usually started from.
- **The downloaded file's path comes from yt-dlp itself.** It used to be
  scraped from the human-readable log, which also carries remote text: a
  playlist title with an embedded line feed could forge a "Destination:"
  line that the History tab would later open. yt-dlp now reports the file
  it moved into place via `--print-to-file`. "Open" in History only launches
  existing media files - never an `.exe`, script or shortcut - and "Open
  folder" only opens folders.
- **"Overwrite" in the ask dialog now overwrites only the file it named.**
  The download re-read the title from the site and applied
  `--force-overwrites` to whatever name came out, so a changed title could
  replace a different existing file. The confirmed path is now pinned.

### Fixed

- A destination whose title contained " to " was recorded with a truncated
  path in History.

## [0.2.5] - 2026-11-15

### Added

- **Download a whole channel.** A new "Whole channel" switch next to the URL
  field turns the field into a channel input: `@name`, a bare name, a `UC...`
  channel id or any channel URL all work, and a channel URL without a tab gets
  `/videos`, the list of uploads. Every upload is then fetched in the best
  quality there is (`bv*+ba/b`, muxed into MKV so VP9/AV1 and Opus need no
  re-encode) into `<channel>/<upload date> - <title> [<id>].mkv` inside the
  chosen folder. The ids of finished videos go into `downloaded.txt` in that
  folder - yt-dlp's own archive format, so an archive from a hand-run
  `--download-archive downloaded.txt` is picked up as well - and starting the
  same channel again only fetches what is new. Retries are raised to 20 with
  a 5 s pause, partial files are resumed, and the status line shows which
  video of how many is running. Cookies, SponsorBlock, subtitles, embedding
  and the speed limit apply as usual; the quality preset is set aside while
  the switch is on.
- When some videos of a channel cannot be downloaded (members-only, private,
  an upcoming premiere), the log says so and that a rerun only retries those.

### Fixed

- A playlist run that met one already existing file was reported as "nothing
  downloaded", even when it had fetched every other entry.

## [0.2.4] - 2026-11-15

### Fixed

- **4K and 1440p downloads no longer come out as 1080p.** The format selector
  for the resolution presets demanded H.264 (`avc1`) in its first choice, but
  YouTube serves H.264 only up to 1080p - anything higher exists as VP9 or AV1
  alone. That first choice therefore always matched the 1080p H.264 stream and
  won before the higher-resolution formats were ever considered. The height is
  now the only hard filter, and H.264 is preferred through the sort order after
  the resolution: at 1080p and below the file is still H.264 as before, while
  4K and 1440p arrive in their real resolution, as VP9 or AV1 in an MP4.
  "Best Quality (H.264)" keeps its H.264 guarantee and with it the 1080p
  ceiling on YouTube; "Best Quality (AV1 preferred)" or the 4K preset are the
  ones that go higher.

## [0.2.3] - 2026-10-24

### Security

- **FFmpeg and Deno are now verified before they are installed.** FFmpeg used
  to come from ffbinaries.com, a third-party mirror whose index could point at
  any download and whose builds are years old; neither it nor Deno was checked
  at all before being run. FFmpeg now comes from BtbN's static GPL builds on
  GitHub (newest release branch, not the development snapshot), and both
  downloads are checked against the sha-256 digest GitHub reports for the
  asset. A missing or mismatching digest fails the install. On macOS and Linux,
  where no such zip build exists, the Setup tab now points to the system
  package manager instead of installing something unverified.
- **A yt-dlp update no longer overwrites the working copy before it is
  verified.** The download now lands in a staging file and is only moved into
  place once its checksum matched, so a failed or tampered download can no
  longer leave the app without yt-dlp, nor sit unverified where it gets run.
  Unpacking ffmpeg, ffprobe and Deno from their zips works the same way.

### Fixed

- Large downloads in the Setup tab no longer abort after three minutes. The
  timeout covered the whole transfer, which a ~200 MB FFmpeg build on a slow
  line cannot meet; connecting and the server's answer are still bounded
  tightly, the transfer itself now only by a one-hour ceiling.

### Changed

- Release notes in the update dialog sit in a framed box of their own with a
  solid scrollbar, so long notes no longer run into the buttons and the
  scrollbar no longer paints over the end of every line.

## [0.2.2] - 2026-09-19

### Fixed

- **The live log stopped jumping around under the mouse.** Moving the pointer
  over the log was enough to make its text jitter by a row or more, several
  times a second. The log only draws the handful of rows that are actually
  visible, which requires every row to be exactly as tall as the view assumes,
  and two things broke that assumption: the row height handed to egui already
  had the item spacing added, which egui then added a second time, so each row
  reserved more space than it drew into; and a long line wrapped onto a second
  visual row while still counting as one, which made the drawn block outgrow
  the height reserved for it. Because the log sticks to the bottom, that larger
  height scrolled the view further down, which changed which lines were
  visible, which changed how much wrapping happened - a loop that never
  settled. It only showed while something asked for continuous repaints, which
  is exactly what hovering does. Rows are now spaced tightly and left
  unwrapped, terminal style, with a horizontal scrollbar so no line becomes
  unreadable. Measured over 140 consecutive frames with nothing changing, the
  view's scroll position moved 10.2 px before and 0.0 px after.

### Changed

- Every dependency is on its current release: egui/eframe 0.29 → 0.36, ureq
  2 → 3, zip 2 → 8, dirs 5 → 7, rfd 0.15 → 0.17, sha2 0.10 → 0.11, plus the
  whole transitive lockfile. Building now needs Rust 1.95 or newer.
- eframe is pulled in with the glow renderer only. Its 0.36 default switched to
  wgpu, which drags in a large graphics stack the app has no use for - and one
  that does not currently build on Windows - while glow is the renderer the app
  has always used.
- Downloads of yt-dlp, FFmpeg and the app's own updates are now HTTPS-only at
  the HTTP-client level (`https_only`), so a redirect that would downgrade the
  transport fails outright instead of being caught afterwards. The check on the
  final URL stays as a second line of defence.

## [0.2.1] - 2026-09-05

### Fixed

- A download died with *"ERROR: Unable to download video: [Errno 22] Invalid
  argument"* the moment a title carried a character outside the system code
  page - one accented letter in a SoundCloud track was enough. With no console
  attached, yt-dlp writes its screen output in that code page, so the line
  naming the file arrived as bytes that are not valid UTF-8; the log reader
  took the undecodable line for the end of the stream and stopped, which closed
  the pipe and killed yt-dlp on its next write. Output from yt-dlp and FFmpeg
  is now decoded leniently, so a line we cannot read costs at most that line.
- yt-dlp is asked for UTF-8 output (`--encoding utf-8`), so such titles also
  appear correctly in the log instead of as mojibake.

## [0.2.0] - 2026-09-04

### Added

- **A download queue.** Links can be lined up with **➕ Add to queue** and are
  then worked off one after another, each with its own state in the list.
  Entries can be added while the queue is already running, removed before
  their turn comes, and cleared once they are done. **Stop** stops the whole
  list rather than just the transfer in flight, and the entry it interrupted
  goes back to waiting so a second **Start** picks up where it left off. With
  nothing queued the tab behaves exactly as before — the list only appears
  once there is something in it.
- **Playlists.** `--no-playlist` used to be wired in, so a playlist or channel
  URL only ever produced its first video. **Download the whole playlist** now
  fetches every entry into a folder named after the list, optionally narrowed
  to a range such as `1-10` or `3,5,7`. The up-front filename probe is skipped
  in this mode, because "the" target name only ever described the first entry.
- **A speed limit** in the advanced options, for a download that should not
  take the whole line.
- **Trim in the Convert tab.** Two timestamps ("1:30" or plain seconds) cut the
  section to convert out of the source. Both bounds are passed as input
  options, so the end stays a position in the *source* rather than an offset
  into the trimmed result, and progress counts against the section instead of
  the whole file. A trimmed file drops the source's chapter marks, which
  describe a timeline it no longer has.
- **A source summary in the Convert tab.** Choosing an input reads its length,
  resolution, frame rate, codecs and size with ffprobe — the tool that was
  already being asked for the pixel format. In custom-bitrate mode the summary
  also estimates how large the result will be.
- **A History tab.** Every finished download and conversion is recorded with
  its file, the URL it came from and the preset it ran with. Entries open the
  file or its folder, copy the path or the link, or load the URL straight back
  into the Download tab. The list is filterable, capped at 200 entries and
  stored in the same config file as everything else.
- **A light theme**, switchable from the ☀/🌙 button in the header or from
  **Appearance** in the Setup tab. The log colours have a second palette so
  they stay readable on a pale background.
- **Keyboard shortcuts**: `Ctrl`+`1`..`5` switch tabs, `Ctrl`+`Enter` starts
  the visible tab, `Esc` stops what is running. A dialog on screen owns the
  keyboard, so `Esc` there still just closes it.
- **Copy** and **Save** buttons above both live logs.

### Changed

- The window title carries the running job's progress, so a minimised window
  still says how far along it is.
- The tab list shows a mark next to a tab whose job is still running.
- The file a download produced is read off yt-dlp's own destination, merge and
  move lines, which is what makes "open this file" in the history possible.
- Spacing, corner rounding and the accent colour were pulled into one place so
  both themes are laid out identically.

## [0.1.5] - 2026-08-19

### Changed

- A YouTube transfer that is rejected mid-download (*"HTTP Error 403:
  Forbidden"*) now drops the web player clients on the very next attempt
  instead of the third. Re-extracting from the same clients hands back the same
  SABR formats, so that middle run was spending a retry on an attempt that had
  already been shown not to work. Plain network failures (500/502/503, reset
  connections, timeouts) still keep their formats and only fetch fresh links.
- Retries fetch the fragments one at a time. Eight parallel range requests on a
  URL the CDN is already unhappy with tend to earn another rejection; the first
  attempt keeps its eight.

## [0.1.4] - 2026-08-16

### Fixed

- WAV downloads no longer fail at the very end with *"Supported filetypes for
  thumbnail embedding are: mp3, mkv/mka, ogg/opus/flac, m4a/mp4/m4v/mov"*. A
  WAV file has nowhere to put cover art, so with **Embed thumbnail/metadata**
  switched on the last post-processing step aborted the run even though the
  audio had already been written. Thumbnail embedding is now skipped for WAV
  only; metadata and chapters are still written, and every other format keeps
  its cover art.
- YouTube downloads that died part-way through with *"unable to download video
  data: HTTP Error 403: Forbidden"* are retried automatically. yt-dlp's own
  retries reuse the media URL that just stopped working, so they cannot get
  past this; the download is now repeated with a freshly extracted URL, keeping
  what the interrupted attempt already wrote, and a third attempt leaves out
  the player clients whose links YouTube tends to cut off.

### Changed

- YouTube's format list is now assembled from yt-dlp's own client rotation
  first. `web_safari` used to be asked first even though YouTube serves that
  client over SABR without a PO token — most of its formats arrive without a
  usable link, and the few that do not are exactly the ones that stop mid
  transfer.
- The failure diagnosis in the log also reads yt-dlp's error output, not just
  its progress output, so the existing hints (Instagram bug, missing formats,
  missing JS runtime) actually appear — plus a new one for a rejected transfer.

## [0.1.3] - 2026-08-09

### Added

- Neutral file names for Instagram downloads. Instagram titles are built from
  the uploader's account name, which ended up in the saved file name. Downloads
  from `instagram.com` are now saved as `video-<1-9999>.mp4` with the number
  drawn at random and checked against the target folder, so an existing file is
  never overwritten.
- **Re-check** button in the Setup tab, which re-reads the yt-dlp / FFmpeg /
  JS-runtime versions on demand.
- The update check now retries transient GitHub failures (timeouts, 5xx) twice
  before reporting an error, and its message no longer repeats the API URL.

### Changed

- Startup is roughly 3 seconds faster. The version probe used to run yt-dlp and
  FFmpeg one after another (~3.6 s in total, during which the Download button
  stayed disabled). The probes now run in parallel, and their result is cached
  against the size and modification time of the binaries — so every start that
  recognises the files it probed last time skips the probe entirely. The cache
  is invalidated automatically when a binary is installed or updated.
- Instagram downloads start faster: because the random name is already known to
  be free, the extra yt-dlp run that resolves the target file name up front is
  skipped.

## [0.1.2] - 2026-07-30

### Added

- **In-app updater.** The app checks this repository for a newer release on
  start (can be turned off) and on demand from the Setup tab, shows what's new,
  and installs it in place. Downloads are verified against the SHA-256 digest
  and file size GitHub reports for the asset; without a valid digest nothing is
  installed and the app only offers to open the release page. During the swap
  the running executable is moved aside to `video_tool.exe.old`, rolled back if
  anything fails, and cleaned up on the next start. Individual versions can be
  skipped.
- English / German / French user interface with English as the default,
  switchable at any time from the header and remembered in the config. *(From
  the unreleased 0.1.1, first shipped here.)*

### Fixed

- The folder button under Save Location was pushed out of its row by the
  adjacent text field and could not be clicked. *(0.1.1)*

### Security

- yt-dlp downloads now fail closed: an unreachable `SHA2-256SUMS` or a missing
  entry previously installed the binary unverified. *(0.1.1)*
- The URL scheme is re-checked after redirects, so a redirect to `http://`
  can no longer downgrade the transport for an executable that is then run.
  *(0.1.1)*
- Windows device names are escaped in file names, and truncation happens before
  trimming so a cut cannot leave a trailing dot or space. *(0.1.1)*

### Changed

- Robustness and performance work from 0.1.1: recovery from mutex poisoning,
  panic guards around the conversion worker, a responsive Stop button, coalesced
  config writes, and a virtualised log view.

## [0.1.0] - 2026-07-26

### Added

- First public release of the Rust/egui port: a single, self-contained Windows
  executable that downloads videos with yt-dlp and converts them with FFmpeg,
  with no Python or runtime required.
- Download tab with quality presets, cookies, existing-file handling,
  SponsorBlock, thumbnail/metadata/subtitle embedding, impersonation and a live
  progress log.
- Convert tab with the full codec matrix (H.264/H.265/AV1/VP9, ProRes, DNxHR,
  Vegas Sync Fix, YouTube/social presets, MP3/WAV), hardware encoder selection,
  CRF or custom bitrate and HDR-aware color preservation.
- Setup tab that installs and updates yt-dlp (stable/nightly/master), FFmpeg and
  Deno into `~/.video_tool_v3/`, shared with the Python version of the app.

[0.2.7]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.2.7
[0.2.6]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.2.6
[0.2.5]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.2.5
[0.2.4]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.2.4
[0.2.3]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.2.3
[0.2.2]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.2.2
[0.2.1]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.2.1
[0.2.0]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.2.0
[0.1.5]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.1.5
[0.1.4]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.1.4
[0.1.3]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.1.3
[0.1.2]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.1.2
[0.1.0]: https://github.com/SystemFunction/video-tool-rust/releases/tag/v0.1.0
