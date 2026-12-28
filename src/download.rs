//! yt-dlp command building and the download worker (ported from _run_download).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use regex::Regex;

use crate::binaries::Binaries;
use crate::consts::{
    ANON_NAME_HOSTS, IMPERSONATE_AUTO_HOSTS, PROGRESS_PREFIX, YTDLP_INSTAGRAM_FIX, YTDLP_MIN_SAFE,
};
use crate::douyin;
use crate::emit::Emitter;
use crate::i18n::{t, tf, Lang};
use crate::sites;
use crate::types::{ConflictDecision, ConflictReq, DownloadOpts, Outcome, Task, UiMsg};
use crate::util;

const PROBE_TIMEOUT: Duration = Duration::from_secs(90);

/// How many runs a single download gets: the normal one plus two retries.
const MAX_ATTEMPTS: usize = 3;

/// How the very first run is configured - no retry concessions yet.
const FIRST_ATTEMPT: Retry = Retry {
    safe_clients: false,
    resume: false,
    low_concurrency: false,
};

/// Breather between attempts - retrying a rejection instantly tends to earn
/// another one.
const RETRY_PAUSE: Duration = Duration::from_secs(3);

/// File in the output folder that records every video a channel run fetched.
/// yt-dlp's own format ("youtube <id>" per line), so one archive serves any
/// number of channels and an archive from a hand-run yt-dlp is picked up too.
pub const CHANNEL_ARCHIVE: &str = "downloaded.txt";

type ChildSlot = Arc<Mutex<Option<Child>>>;

pub struct DlCtx {
    pub bin: Arc<Binaries>,
    pub em: Emitter,
    pub cancel: Arc<AtomicBool>,
    pub child: ChildSlot,
    pub js_runtime: String,
    pub ytdlp_version: String,
    pub lang: Lang,
}

impl DlCtx {
    fn t(&self, key: &'static str) -> &'static str {
        t(self.lang, key)
    }
    fn tf(&self, key: &'static str, args: &[&str]) -> String {
        tf(self.lang, key, args)
    }
}

/// How a repeated attempt differs from the first one.
///
/// YouTube hands out media URLs that can stop working part-way through the
/// transfer, so a retry is only useful if it extracts fresh ones - and if it
/// keeps what the interrupted attempt already wrote.
#[derive(Clone, Copy, Default)]
pub struct Retry {
    /// Drop the web player clients, whose URLs are the ones that die.
    pub safe_clients: bool,
    /// Keep the partial file even when the user asked to overwrite.
    pub resume: bool,
    /// Fetch the fragments one at a time. Eight parallel range requests on a
    /// URL the CDN is already unhappy with only invite another rejection.
    pub low_concurrency: bool,
}

/// Why a run failed, as far as it changes what the next one should do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Failure {
    /// The CDN turned the transfer down (403). The URLs are the problem.
    Rejected,
    /// The connection or the server gave out - the same formats are still fine.
    Flaky,
}

/// The run that follows `prev` after a `kind` failure.
fn next_retry(prev: Retry, kind: Failure) -> Retry {
    Retry {
        // Re-extracting from the same web clients hands back the same SABR
        // formats, so a rejection goes straight to the clients that still
        // serve plain URLs instead of spending a run on an identical attempt.
        safe_clients: prev.safe_clients || kind == Failure::Rejected,
        resume: true,
        low_concurrency: true,
    }
}

/// What this particular run should write, and how hard it should try.
#[derive(Clone, Copy, Default)]
pub struct Attempt<'a> {
    /// Output template replacing the default one, e.g. a renamed target.
    pub outtmpl: Option<&'a str>,
    pub force_overwrite: bool,
    pub retry: Retry,
}

/// Builds the yt-dlp command line as (program, args...).
pub fn build_download_cmd(
    bin: &Binaries,
    url: &str,
    out_dir: &str,
    quality: &str,
    cookies: &Option<String>,
    opts: &DownloadOpts,
    attempt: Attempt,
) -> Vec<String> {
    let Attempt { outtmpl, force_overwrite, retry } = attempt;
    // A channel run brings its own format choice; reading the preset as a
    // video one keeps the audio-only special cases below out of its way.
    let quality = if opts.channel { "best" } else { quality };
    let mut cmd: Vec<String> = vec![bin.ytdlp_path()];
    let push = |c: &mut Vec<String>, items: &[&str]| {
        for it in items {
            c.push((*it).to_string());
        }
    };

    match quality {
        // A channel run takes whatever is best, codec regardless - which on
        // YouTube means VP9/AV1 with Opus. MKV holds those as they are, where
        // MP4 would need the audio re-encoded, so the streams are only muxed.
        _ if opts.channel => push(
            &mut cmd,
            &["-f", "bv*+ba/b", "--merge-output-format", "mkv"],
        ),
        "audio_wav" => push(
            &mut cmd,
            &[
                "-x",
                "--audio-format",
                "wav",
                "--postprocessor-args",
                "ExtractAudio:-ar 48000 -ac 2 -c:a pcm_s16le",
            ],
        ),
        "audio" => push(
            &mut cmd,
            &[
                "-x",
                "--audio-format",
                "mp3",
                "--audio-quality",
                "0",
                "--postprocessor-args",
                "ExtractAudio:-codec:a libmp3lame -b:a 320k -ar 44100 -ac 2",
            ],
        ),
        "audio_opus" => push(
            &mut cmd,
            &["-x", "--audio-format", "opus", "--audio-quality", "0"],
        ),
        _ => {
            push(
                &mut cmd,
                &[
                    "--merge-output-format",
                    "mp4",
                    "--postprocessor-args",
                    "Merger:-c:a aac -b:a 192k -ar 48000 -ac 2 -movflags +faststart",
                    "--postprocessor-args",
                    "Metadata:-movflags +faststart",
                    "--postprocessor-args",
                    "EmbedThumbnail:-movflags +faststart",
                ],
            );
            if quality == "best_av1" {
                push(
                    &mut cmd,
                    &[
                        "-f",
                        "bv*[vcodec^=av01]+ba/bv*[vcodec^=avc1]+ba[acodec^=mp4a]/bv*[vcodec^=avc1]+ba/bv*+ba/b",
                        "-S",
                        "vcodec:av01,res,acodec:m4a",
                    ],
                );
            } else if quality == "best" {
                push(
                    &mut cmd,
                    &[
                        "-f",
                        "bv*[vcodec^=avc1]+ba[acodec^=mp4a]/bv*[vcodec^=avc1]+ba/bv*+ba/b",
                        "-S",
                        "vcodec:h264,res,acodec:m4a",
                    ],
                );
            } else {
                // The height is the only hard filter; the codec preference
                // lives in -S, after the resolution. YouTube serves H.264 up
                // to 1080p only, so an avc1 filter in front made every 1440p
                // and 4K request settle for 1080p - while at a height H.264
                // does exist, it still wins over VP9/AV1.
                let f = format!(
                    "bv*[height<={q}]+ba/b[height<={q}]/bv*+ba/b",
                    q = quality
                );
                let s = format!("res:{q},vcodec:h264,acodec:m4a", q = quality);
                cmd.push("-f".into());
                cmd.push(f);
                cmd.push("-S".into());
                cmd.push(s);
            }
        }
    }

    // Base args. The directory is a literal path but the template language
    // treats '%' as a field marker, so a folder like "50% off" would expand
    // into something unrelated - escape it before appending the pattern.
    let default_tmpl = {
        // Escaping only doubles '%', so joining the pattern on afterwards is
        // still a plain path join.
        let mut tmpl = PathBuf::from(util::escape_outtmpl(&Path::new(out_dir).to_string_lossy()));
        if opts.channel {
            // Sorted by date inside one folder per channel; the id keeps two
            // uploads with the same title apart.
            tmpl.push("%(channel,uploader|Channel)s");
            tmpl.push("%(upload_date)s - %(title).150B [%(id)s].%(ext)s");
        } else if opts.playlist {
            // A playlist drops dozens of files into the folder, so it gets one
            // of its own. The comma chain picks the first field the extractor
            // actually filled; the default keeps the path from collapsing when
            // it filled none.
            tmpl.push("%(playlist_title,playlist_id,uploader|Playlist)s");
            tmpl.push("%(playlist_index)s - %(title).150B.%(ext)s");
        } else if let Some(title) = &opts.fixed_title {
            tmpl.push(format!("{}.%(ext)s", util::escape_outtmpl(title)));
        } else {
            tmpl.push("%(title).200B.%(ext)s");
        }
        tmpl.to_string_lossy().to_string()
    };
    // A channel run goes on for hours, so it rides out longer hiccups.
    let retries = if opts.channel { "20" } else { "10" };
    let mut base: Vec<String> = vec![
        "--newline".into(),
        if opts.playlist || opts.channel { "--yes-playlist".into() } else { "--no-playlist".into() },
        "--retries".into(),
        retries.into(),
        "--fragment-retries".into(),
        retries.into(),
        "--concurrent-fragments".into(),
        if retry.low_concurrency { "1".into() } else { "8".into() },
        "--extractor-retries".into(),
        "3".into(),
        "--throttled-rate".into(),
        "100K".into(),
        "--sleep-requests".into(),
        "1".into(),
        "--no-mtime".into(),
        // Without this yt-dlp writes its screen output in the ANSI code page
        // (cp1252 on a German Windows), so a title carrying anything outside
        // that page arrived as bytes we cannot decode. The frozen build
        // ignores PYTHONIOENCODING, hence the option rather than an env var -
        // see `util::lossy_lines` for why such a line used to be fatal.
        "--encoding".into(),
        "utf-8".into(),
        // The first "download:" only tells yt-dlp which kind of progress the
        // template is for and is not printed; the prefix after it is ours.
        "--progress-template".into(),
        format!(
            "download:{PROGRESS_PREFIX}%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s"
        ),
        "-o".into(),
        outtmpl.map(|s| s.to_string()).unwrap_or(default_tmpl),
    ];
    if opts.channel {
        // The archive is what makes a rerun cheap: everything listed in it is
        // skipped before a single format is requested.
        base.push("--download-archive".into());
        base.push(Path::new(out_dir).join(CHANNEL_ARCHIVE).to_string_lossy().to_string());
        base.push("--retry-sleep".into());
        base.push("5".into());
        base.push("--continue".into());
    } else if opts.playlist && !opts.playlist_items.trim().is_empty() {
        base.push("--playlist-items".into());
        base.push(opts.playlist_items.trim().to_string());
    }
    if !opts.rate_limit.trim().is_empty() {
        base.push("--limit-rate".into());
        base.push(opts.rate_limit.trim().to_string());
    }
    if force_overwrite {
        base.push("--force-overwrites".into());
        // --force-overwrites implies --no-continue. On a retry the half-written
        // file is from our own interrupted attempt, so resuming it is right;
        // the later option wins, and overwriting stays on.
        if retry.resume {
            base.push("--continue".into());
        }
    }

    // YouTube player clients
    let has_cookies = cookies.is_some() || !opts.cookiefile.is_empty();
    let player_clients = if retry.safe_clients {
        // Unless a PO token is supplied, YouTube pushes the web clients onto
        // SABR streaming: most of their formats come back without a URL, and
        // the few that keep one are bound to a token we do not have, so the
        // CDN starts answering 403 a few percent into the transfer. The
        // default rotation and the VR client still serve plain URLs.
        "default,android_vr"
    } else if opts.potoken {
        "mweb,tv_simply,web_safari,web_embedded,web_creator"
    } else if has_cookies {
        "default,web_safari,web_creator,web_embedded"
    } else {
        // Default first: yt-dlp's own rotation picks clients that actually
        // hand out downloadable URLs, and whatever it finds must not be
        // shadowed by a same-numbered SABR format from web_safari.
        "default,web_safari"
    };
    base.push("--extractor-args".into());
    base.push(format!("youtube:player_client={player_clients}"));

    // Name the exact ffmpeg rather than leaving yt-dlp to look one up: its own
    // search is not the app's, and the verified copy in bin/ is the one meant.
    let ffmpeg = bin.ffmpeg_path();
    if Path::new(&ffmpeg).is_file() {
        base.push("--ffmpeg-location".into());
        base.push(ffmpeg);
    }

    if !opts.plugins_dir.is_empty() {
        base.push("--plugin-dirs".into());
        base.push("default".into());
        base.push("--plugin-dirs".into());
        base.push(opts.plugins_dir.clone());
    }
    if !opts.potoken_url.trim().is_empty() {
        base.push("--extractor-args".into());
        base.push(format!(
            "youtubepot-bgutilhttp:base_url={}",
            opts.potoken_url.trim()
        ));
    }

    // A bare media URL has no thumbnail or chapters, and its "title" is a piece
    // of the URL - nothing worth writing into the file.
    if opts.embed && opts.fixed_title.is_none() {
        // WAV has no container slot for cover art - yt-dlp aborts the whole
        // postprocessing chain with "Supported filetypes for thumbnail
        // embedding are: ..." if we ask for it anyway.
        if quality != "audio_wav" {
            base.push("--embed-thumbnail".into());
        }
        base.push("--embed-metadata".into());
        base.push("--embed-chapters".into());
    }

    let is_audio = matches!(quality, "audio" | "audio_wav" | "audio_opus");
    if opts.subs && !is_audio {
        let langs = if opts.subs_lang.is_empty() {
            "en,de".to_string()
        } else {
            opts.subs_lang.clone()
        };
        base.push("--write-subs".into());
        base.push("--write-auto-subs".into());
        base.push("--sub-langs".into());
        base.push(langs);
        base.push("--embed-subs".into());
        base.push("--convert-subs".into());
        base.push("srt".into());
    }

    if opts.sponsorblock {
        base.push("--sponsorblock-remove".into());
        base.push("sponsor,selfpromo,interaction".into());
        base.push("--sponsorblock-mark".into());
        base.push("all".into());
    }

    // Anti-bot impersonation (auto-enabled for hard hosts).
    let mut impersonate = opts.impersonate;
    if !impersonate && opts.impersonate_available {
        impersonate = sites::host_in(url, IMPERSONATE_AUTO_HOSTS);
    }
    if impersonate {
        base.push("--impersonate".into());
        base.push("chrome".into());
    }

    // Cookies (prepended, mirroring the original ordering).
    if !opts.cookiefile.is_empty() {
        let mut prefixed = vec!["--cookies".to_string(), opts.cookiefile.clone()];
        prefixed.append(&mut base);
        base = prefixed;
    } else if let Some(c) = cookies {
        let mut prefixed = vec!["--cookies-from-browser".to_string(), c.clone()];
        prefixed.append(&mut base);
        base = prefixed;
    }

    cmd.append(&mut base);
    cmd.push(url.to_string());
    cmd
}

/// For hosts that put the uploader's name into the title, returns the output
/// template for a neutral "video-1234.<ext>" plus that stem for the log.
///
/// The number is drawn once per download so the pre-flight name probe and the
/// download itself agree on the target.
fn anon_outtmpl(url: &str, out_dir: &str) -> Option<(String, String)> {
    if !sites::host_in(url, ANON_NAME_HOSTS) {
        return None;
    }
    let stem = util::pick_anon_stem(Path::new(out_dir));
    // The stem is "video-<digits>" and carries no '%', so only the directory
    // needs escaping before the template is joined onto it.
    let mut tmpl = PathBuf::from(util::escape_outtmpl(&Path::new(out_dir).to_string_lossy()));
    tmpl.push(format!("{stem}.%(ext)s"));
    Some((tmpl.to_string_lossy().to_string(), stem))
}

fn spawn(bin: &Binaries, args: &[String]) -> Command {
    let mut cmd = Command::new(&args[0]);
    cmd.args(&args[1..]);
    bin.prepare(&mut cmd);
    cmd
}

/// How long the media URLs of a name probe are trusted. They live for hours,
/// but a dialog left open over lunch should not start with stale ones.
const INFO_MAX_AGE: Duration = Duration::from_secs(10 * 60);

/// What the name probe already extracted, kept for the download that follows.
///
/// Extraction takes most of the time before a download starts (about ten
/// seconds on YouTube), and the probe used to throw it away only for the real
/// run to do it all again. The file can carry session cookies, so it is
/// removed as soon as this value goes away.
struct ProbedInfo {
    path: PathBuf,
    taken: Instant,
}

impl ProbedInfo {
    fn new(bin: &Binaries) -> Self {
        let n = REPORT_SEQ.fetch_add(1, Ordering::Relaxed);
        let path = bin.app_dir.join(format!("info-{}-{n}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        ProbedInfo { path, taken: Instant::now() }
    }

    fn usable(&self) -> bool {
        self.taken.elapsed() < INFO_MAX_AGE
            && std::fs::metadata(&self.path).is_ok_and(|m| m.len() > 0)
    }

    /// Takes the place of the URL on the command line.
    fn argument(&self) -> String {
        format!("--load-info-json={}", self.path.to_string_lossy())
    }
}

impl Drop for ProbedInfo {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Removes hand-over files a crashed earlier session left behind. The age
/// limit keeps a second running instance out of it.
pub fn cleanup_leftovers(app_dir: &Path) {
    for entry in std::fs::read_dir(app_dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let ours = (name.starts_with("info-") && name.ends_with(".json"))
            || (name.starts_with("produced-") && name.ends_with(".txt"));
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > Duration::from_secs(24 * 60 * 60));
        if ours && old {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Resolves the file yt-dlp *would* write (via --print filename), or None,
/// along with the metadata it extracted on the way.
fn probe_target_path(
    ctx: &DlCtx,
    url: &str,
    out_dir: &str,
    quality: &str,
    cookies: &Option<String>,
    opts: &DownloadOpts,
) -> Option<(PathBuf, Option<ProbedInfo>)> {
    let info = ProbedInfo::new(&ctx.bin);
    let cmd = build_download_cmd(&ctx.bin, url, out_dir, quality, cookies, opts, Attempt::default());
    // Same command, but simulated and printing only the resulting file name.
    let mut probe: Vec<String> = cmd[..cmd.len() - 1].to_vec();
    probe.extend([
        "--simulate".into(),
        "--no-warnings".into(),
        "--print".into(),
        "filename".into(),
        "--print-to-file".into(),
        "%()j".into(),
        util::escape_outtmpl(&info.path.to_string_lossy()),
        cmd[cmd.len() - 1].clone(),
    ]);

    let mut command = spawn(&ctx.bin, &probe);
    command.stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = command.spawn().ok()?;
    let stdout = child.stdout.take()?;
    *util::lock(&ctx.child) = Some(child);

    // Read on a helper thread. Reading inline would block in `lines()` until
    // yt-dlp produced output, so an extractor that stalls without printing
    // anything would hang here forever - the deadline below was unreachable.
    let (line_tx, line_rx) = mpsc::channel::<String>();
    thread::spawn(move || {
        for line in util::lossy_lines(stdout) {
            let t = line.trim().to_string();
            if !t.is_empty() && line_tx.send(t).is_err() {
                return;
            }
        }
    });

    let mut lines: Vec<String> = Vec::new();
    let deadline = std::time::Instant::now() + PROBE_TIMEOUT;
    loop {
        if ctx.cancel.load(Ordering::SeqCst) || std::time::Instant::now() >= deadline {
            break;
        }
        match line_rx.recv_timeout(Duration::from_millis(200)) {
            Ok(line) => lines.push(line),
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    // Take the child out of the slot before waiting on it, so the Stop button
    // on the UI thread never blocks behind a `wait()`.
    let child = util::lock(&ctx.child).take();
    let status = child.map(|mut c| {
        let _ = c.kill();
        c.wait()
    });
    let ok = matches!(status, Some(Ok(s)) if s.success());
    if !ok || ctx.cancel.load(Ordering::SeqCst) {
        // yt-dlp exits non-zero on kill; only trust output when it succeeded.
        if lines.is_empty() {
            return None;
        }
    }

    // More than one name means a list slipped through; its metadata is not one
    // document and cannot be handed on.
    let info = (ok && lines.len() == 1 && info.usable()).then_some(info);
    let last = lines.last()?;
    let mut target = PathBuf::from(last);
    if let Some(ext) = util::audio_ext_by_quality(quality) {
        let cur = target
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if cur != ext {
            target.set_extension(ext);
        }
    }
    Some((target, info))
}

fn log_preflight_hints(ctx: &DlCtx, url: &str, quality: &str, cookies: &Option<String>, opts: &DownloadOpts) {
    let has_cookies = cookies.is_some() || !opts.cookiefile.is_empty();
    let is_audio = !opts.channel && matches!(quality, "audio" | "audio_wav" | "audio_opus");
    if sites::host_in(url, &["youtube.com", "youtu.be"]) && !is_audio {
        if ctx.js_runtime.is_empty() {
            ctx.em.log(Task::Download, ctx.t("dlw.warn_nojs"));
        } else if !has_cookies && !opts.potoken {
            ctx.em.log(Task::Download, ctx.t("dlw.note_nocookies"));
        }
    }
    if sites::host_in(url, &["instagram.com"]) {
        if util::ytdlp_older_than(&ctx.ytdlp_version, YTDLP_INSTAGRAM_FIX) {
            ctx.em.log(
                Task::Download,
                ctx.tf("dlw.warn_ig_old", &[&ctx.ytdlp_version]),
            );
        }
        if !has_cookies {
            ctx.em.log(Task::Download, ctx.t("dlw.note_ig_cookies"));
        }
        if !opts.impersonate_available {
            ctx.em.log(Task::Download, ctx.t("dlw.warn_ig_impersonate"));
        }
    }
}

/// (outtmpl, force_overwrite, cancelled); `info` receives the probe's metadata.
fn resolve_conflict(
    ctx: &DlCtx,
    url: &str,
    out_dir: &str,
    quality: &str,
    cookies: &Option<String>,
    opts: &DownloadOpts,
    info: &mut Option<ProbedInfo>,
) -> (Option<String>, bool, bool) {
    match opts.conflict.as_str() {
        "overwrite" => return (None, true, false),
        "skip" => return (None, false, false),
        _ => {}
    }

    ctx.em.status(Task::Download, ctx.t("dlw.checking_target"));
    let target = probe_target_path(ctx, url, out_dir, quality, cookies, opts);
    if ctx.cancel.load(Ordering::SeqCst) {
        return (None, false, true);
    }
    let target = match target {
        Some((t, probed)) => {
            *info = probed;
            t
        }
        None => {
            ctx.em.log(Task::Download, ctx.t("dlw.no_target_name"));
            return (None, false, false);
        }
    };
    if !target.exists() {
        ctx.em.log(
            Task::Download,
            ctx.tf("dlw.target_file", &[&file_name(&target)]),
        );
        return (None, false, false);
    }

    if opts.conflict == "rename" {
        let new_path = util::unique_path(&target);
        ctx.em.log(
            Task::Download,
            ctx.tf(
                "dlw.exists_saving_as",
                &[&file_name(&target), &file_name(&new_path)],
            ),
        );
        return (Some(util::outtmpl_for(&new_path)), false, false);
    }

    // "ask" -> hand the decision to the UI and block until it answers.
    let suggestion = util::unique_path(&target);
    let (reply_tx, reply_rx) = mpsc::channel::<ConflictDecision>();
    ctx.em.status(Task::Download, ctx.t("dlw.waiting_decision"));
    ctx.em.send(UiMsg::Conflict(ConflictReq {
        target: target.clone(),
        suggestion: file_name(&suggestion),
        reply: reply_tx,
    }));

    loop {
        if ctx.cancel.load(Ordering::SeqCst) {
            return (None, false, true);
        }
        match reply_rx.recv_timeout(Duration::from_millis(250)) {
            Ok(ConflictDecision::Overwrite) => {
                ctx.em.log(
                    Task::Download,
                    ctx.tf("dlw.overwriting", &[&file_name(&target)]),
                );
                // The consent covers this one file. Left to the default
                // template, the real run would derive the name again from
                // fresh remote metadata, and --force-overwrites would then
                // apply to whichever existing file that name happens to hit.
                return (Some(util::outtmpl_for(&target)), true, false);
            }
            Ok(ConflictDecision::Rename(p)) => {
                ctx.em
                    .log(Task::Download, ctx.tf("dlw.saving_as", &[&file_name(&p)]));
                return (Some(util::outtmpl_for(&p)), false, false);
            }
            Ok(ConflictDecision::Skip) => return (None, false, true),
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return (None, false, true),
        }
    }
}

/// The download worker (runs on its own thread).
pub fn run_download(
    ctx: DlCtx,
    url: String,
    out_dir: String,
    quality: String,
    cookies: Option<String>,
    opts: DownloadOpts,
) {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run_download_inner(&ctx, &url, &out_dir, &quality, &cookies, &opts);
    }));
    if result.is_err() {
        ctx.em.log(Task::Download, ctx.t("dlw.panic"));
        ctx.em.status(Task::Download, ctx.t("dlw.failed"));
    }
    *util::lock(&ctx.child) = None;
    ctx.em.busy(Task::Download, false);
}

/// Shortest gap between two progress updates shown to the user.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(150);

/// Percentage, speed and remaining time of a progress line. yt-dlp has no
/// speed or time to offer at the start of each stream; a dash stands in then.
fn parse_progress(line: &str) -> Option<(f32, &str, &str)> {
    let mut parts = line.strip_prefix(PROGRESS_PREFIX)?.split('|').map(str::trim);
    let percent = parts.next()?.strip_suffix('%')?.trim().parse().ok()?;
    let mut known = || {
        let value = parts.next()?;
        let unknown = value.is_empty() || value.starts_with("Unknown") || value.starts_with('N');
        Some(if unknown { "–" } else { value })
    };
    Some((percent, known()?, known()?))
}

/// Lines kept for the diagnosis of a failed run. The error is at the end, and
/// a channel run over thousands of videos must not pile up its whole output.
const COLLECT_MAX: usize = 500;

type Collected = Arc<Mutex<VecDeque<String>>>;

fn remember_line(collected: &Collected, line: &str) {
    let mut lines = util::lock(collected);
    if lines.len() >= COLLECT_MAX {
        lines.pop_front();
    }
    lines.push_back(line.to_lowercase());
}

/// What one yt-dlp run ended up doing.
struct RunOutcome {
    code: i32,
    skipped_existing: bool,
    /// The last lines the run printed on either stream, lowercased.
    logs: String,
    /// The file the run says it wrote, when one of its lines named it.
    produced: Option<PathBuf>,
}

/// Distinguishes the per-run report files of overlapping or repeated runs.
static REPORT_SEQ: AtomicUsize = AtomicUsize::new(0);

/// Where one yt-dlp run reports the file it finally wrote.
///
/// The path comes from yt-dlp's `--print-to-file after_move:...`, a statement
/// about the file it actually moved into place. It used to be scraped from the
/// human-readable log instead, which also carries remote text: a playlist
/// title with an embedded line feed could forge a "Destination:" line that the
/// History tab would later probe and hand to the shell.
fn report_file(bin: &Binaries) -> PathBuf {
    let n = REPORT_SEQ.fetch_add(1, Ordering::Relaxed);
    bin.app_dir.join(format!("produced-{}-{n}.txt", std::process::id()))
}

/// The last file named in a run's report, if it wrote one.
fn read_report(path: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(path).ok()?;
    text.lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .map(PathBuf::from)
}

/// Runs yt-dlp once, feeding progress and log lines to the UI.
///
/// `None` means the process could not be started at all - status and log
/// already say so.
fn run_ytdlp(ctx: &DlCtx, cmd: &[String]) -> Option<RunOutcome> {
    // The report option goes in front of the URL, which stays the last word.
    let report = report_file(&ctx.bin);
    let _ = std::fs::remove_file(&report);
    let mut cmd = cmd.to_vec();
    let url = cmd.pop()?;
    cmd.push("--print-to-file".into());
    cmd.push("after_move:%(filepath)s".into());
    // The file name is read as an output template, so '%' must be escaped.
    cmd.push(util::escape_outtmpl(&report.to_string_lossy()));
    cmd.push(url);
    let mut command = spawn(&ctx.bin, &cmd);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => {
            ctx.em
                .log(Task::Download, ctx.tf("common.error", &[&e.to_string()]));
            ctx.em.status(Task::Download, ctx.t("dlw.failed"));
            return None;
        }
    };
    let (Some(stdout), Some(stderr)) = (child.stdout.take(), child.stderr.take()) else {
        let _ = child.kill();
        ctx.em.status(Task::Download, ctx.t("dlw.failed"));
        return None;
    };
    *util::lock(&ctx.child) = Some(child);

    // Forward stderr to the log on a helper thread. yt-dlp reports its errors
    // there, so the collected copy is what the diagnosis below reads.
    let collected: Collected = Arc::default();
    let em_err = ctx.em.clone();
    let err_lines = Arc::clone(&collected);
    let err_handle = thread::spawn(move || {
        for line in util::lossy_lines(stderr) {
            let t = line.trim();
            if !t.is_empty() {
                remember_line(&err_lines, t);
                em_err.log(Task::Download, t.to_string());
            }
        }
    });

    let generic_re = Regex::new(r"(\d+(?:\.\d+)?)%").unwrap();
    // "[download] Downloading item 5 of 300" - where a list run stands.
    let item_re = Regex::new(r"^\[download\] Downloading item (\d+) of (\d+)").unwrap();
    let mut item: Option<String> = None;
    let mut last_progress: Option<Instant> = None;
    let mut skipped_existing = false;

    for line in util::lossy_lines(stdout) {
        let line = line.trim().to_string();
        if line.is_empty() {
            continue;
        }
        let is_progress = line.starts_with(PROGRESS_PREFIX);
        if is_progress {
            // yt-dlp prints one of these per received block, hundreds a second
            // on a fast line. Nobody can read that, and none of it matters to
            // the diagnosis, so it is thinned out and not collected.
            if last_progress.is_some_and(|t| t.elapsed() < PROGRESS_INTERVAL) {
                continue;
            }
            last_progress = Some(Instant::now());
        }
        ctx.em.log(Task::Download, line.clone());
        if !is_progress {
            remember_line(&collected, &line);
        }
        if let Some(m) = item_re.captures(&line) {
            item = Some(format!("{}/{}", &m[1], &m[2]));
        }
        // The per-file status, led by the list position when there is one.
        let with_item = |s: String| match &item {
            Some(i) => format!("[{i}] {s}"),
            None => s,
        };
        if line.to_lowercase().contains("has already been downloaded") {
            skipped_existing = true;
        }
        if is_progress {
            if let Some((percent, speed, eta)) = parse_progress(&line) {
                ctx.em.progress(Task::Download, (percent / 100.0).clamp(0.0, 1.0));
                ctx.em.status(
                    Task::Download,
                    with_item(ctx.tf("dlw.progress_status", &[&format!("{percent:.1}"), speed, eta])),
                );
            }
        } else if let Some(m) = generic_re.captures(&line) {
            if let Ok(p) = m[1].parse::<f32>() {
                ctx.em.progress(Task::Download, (p / 100.0).clamp(0.0, 1.0));
                ctx.em.status(
                    Task::Download,
                    with_item(ctx.tf("dlw.downloading_pct", &[&m[1]])),
                );
            }
        }
    }
    err_handle.join().ok();

    // Bound to a local first: a guard used directly as the match scrutinee
    // would stay alive for the whole match and hold the lock across `wait()`.
    let child = util::lock(&ctx.child).take();
    let code = match child {
        Some(mut c) => c.wait().ok().and_then(|s| s.code()).unwrap_or(-1),
        None => -1, // Stop already killed it
    };

    let logs = util::lock(&collected).make_contiguous().join("\n");
    let produced = read_report(&report);
    let _ = std::fs::remove_file(&report);
    Some(RunOutcome {
        code,
        skipped_existing,
        logs,
        produced,
    })
}

/// Classifies a failed run, or `None` if a second attempt would be pointless.
///
/// The 403 is the interesting one: YouTube accepts the first few megabytes and
/// then rejects the rest of the transfer, which yt-dlp's own `--retries` cannot
/// fix because they reuse the very URL that just died. It is told apart from
/// the plain network hiccups because only it says something about the formats
/// that were picked.
fn failure_kind(logs: &str) -> Option<Failure> {
    const REJECTED: [&str; 2] = ["http error 403", "unable to download video data"];
    const FLAKY: [&str; 5] = [
        "http error 500",
        "http error 502",
        "http error 503",
        "connection reset",
        "the read operation timed out",
    ];
    if REJECTED.iter().any(|n| logs.contains(n)) {
        Some(Failure::Rejected)
    } else if FLAKY.iter().any(|n| logs.contains(n)) {
        Some(Failure::Flaky)
    } else {
        None
    }
}

/// Sleeps unless Stop is pressed; `false` means the wait was cut short.
fn sleep_cancellable(ctx: &DlCtx, total: Duration) -> bool {
    let deadline = std::time::Instant::now() + total;
    while std::time::Instant::now() < deadline {
        if ctx.cancel.load(Ordering::SeqCst) {
            return false;
        }
        thread::sleep(Duration::from_millis(100));
    }
    true
}

fn run_download_inner(
    ctx: &DlCtx,
    url: &str,
    out_dir: &str,
    quality: &str,
    cookies: &Option<String>,
    opts: &DownloadOpts,
) {
    // Older releases let a remote title pick any extension for the file they
    // write - .exe and .dll included (CVE-2024-38519). The default output
    // folder is the one the portable exe is usually started from, so such a
    // build is refused outright rather than merely warned about.
    if util::ytdlp_older_than(&ctx.ytdlp_version, YTDLP_MIN_SAFE) {
        ctx.em.log(
            Task::Download,
            ctx.tf("dlw.ytdlp_unsafe", &[&ctx.ytdlp_version, YTDLP_MIN_SAFE]),
        );
        ctx.em.status(Task::Download, ctx.t("dlw.failed"));
        ctx.em.toast(ctx.t("dlw.failed"), true);
        ctx.em.send(UiMsg::Finished(Task::Download, Outcome::Failed));
        return;
    }
    log_preflight_hints(ctx, url, quality, cookies, opts);

    // With cookies yt-dlp's own Douyin extractor works and offers more
    // formats; without them it always fails, so the video is looked up here.
    let has_cookies = cookies.is_some() || !opts.cookiefile.is_empty();
    let resolved = if sites::is_douyin(url) && !opts.channel && !has_cookies {
        ctx.em.status(Task::Download, ctx.t("dlw.resolving"));
        match douyin::resolve(url, quality) {
            Ok(media) => Some(media),
            Err(e) => {
                ctx.em.log(Task::Download, ctx.tf("dlw.douyin_failed", &[&e]));
                None
            }
        }
    } else {
        None
    };
    let resolved_opts;
    let (url, opts) = match &resolved {
        Some(media) => {
            let title: String = util::sanitize_filename(&media.title).chars().take(100).collect();
            let name = format!("{} [{}]", title.trim(), media.id);
            ctx.em.log(Task::Download, ctx.tf("dlw.douyin_found", &[&media.title]));
            resolved_opts = DownloadOpts {
                fixed_title: Some(name.trim().to_string()),
                playlist: false,
                ..opts.clone()
            };
            (media.url.as_str(), &resolved_opts)
        }
        None => (url, opts),
    };

    // A freshly drawn "video-1234" is already known to be free, so the whole
    // conflict dance - including a second yt-dlp run just to learn the target
    // name - is skipped and the download starts right away.
    // A channel run names its files itself, archive and all.
    let anon = if opts.channel { None } else { anon_outtmpl(url, out_dir) };
    let mut info: Option<ProbedInfo> = None;
    let (outtmpl, force_overwrite, cancelled) = match &anon {
        Some((tmpl, stem)) => {
            ctx.em.log(Task::Download, ctx.tf("dlw.anon_name", &[stem]));
            (Some(tmpl.clone()), false, false)
        }
        // The archive decides what is new, so nothing is ever overwritten.
        None if opts.channel => {
            let archive = Path::new(out_dir).join(CHANNEL_ARCHIVE);
            ctx.em.log(
                Task::Download,
                ctx.tf("dlw.channel_mode", &[&archive.to_string_lossy()]),
            );
            (None, false, false)
        }
        // A playlist writes many files, so probing for "the" target name would
        // only ever describe its first entry. yt-dlp's own per-file handling
        // takes over instead.
        None if opts.playlist => {
            ctx.em.log(Task::Download, ctx.t("dlw.playlist_mode"));
            (None, opts.conflict == "overwrite", false)
        }
        None => resolve_conflict(ctx, url, out_dir, quality, cookies, opts, &mut info),
    };
    if cancelled {
        let stopped = ctx.cancel.load(Ordering::SeqCst);
        ctx.em.progress(Task::Download, -1.0);
        if stopped {
            ctx.em.status(Task::Download, ctx.t("status.cancelled"));
            ctx.em.log(Task::Download, ctx.t("dlw.cancelled_log"));
            ctx.em.send(UiMsg::Finished(Task::Download, Outcome::Cancelled));
        } else {
            ctx.em.status(Task::Download, ctx.t("dlw.skipped_status"));
            ctx.em.log(Task::Download, ctx.t("dlw.skipped_log"));
            ctx.em.toast(ctx.t("dlw.skipped_toast"), true);
            ctx.em.send(UiMsg::Finished(Task::Download, Outcome::Skipped));
        }
        return;
    }

    // The media URLs YouTube hands out can stop working part-way through the
    // transfer; a fresh run gets fresh ones, so a stalled 403 is retried here
    // instead of being reported as a dead end.
    let mut attempt = 0usize;
    let mut retry = FIRST_ATTEMPT;
    let (code, skipped_existing, joined, produced) = loop {
        let mut cmd = build_download_cmd(
            &ctx.bin,
            url,
            out_dir,
            quality,
            cookies,
            opts,
            Attempt {
                outtmpl: outtmpl.as_deref(),
                force_overwrite,
                retry,
            },
        );
        ctx.em.status(Task::Download, ctx.t("status.downloading"));

        // The first run picks up where the name probe left off.
        let probed = info.take().filter(ProbedInfo::usable);
        if let (Some(probed), Some(last)) = (&probed, cmd.last_mut()) {
            *last = probed.argument();
        }
        let Some(run) = run_ytdlp(ctx, &cmd) else {
            return;
        };
        if probed.is_some() && run.code != 0 && !ctx.cancel.load(Ordering::SeqCst) {
            // Whatever went wrong, a regular run deserves its full chances
            // before the failure counts.
            ctx.em.log(Task::Download, ctx.t("dlw.info_retry"));
            continue;
        }
        let spent = attempt + 1 >= MAX_ATTEMPTS || ctx.cancel.load(Ordering::SeqCst);
        let next = failure_kind(&run.logs).filter(|_| run.code != 0 && !spent);
        let Some(kind) = next else {
            break (run.code, run.skipped_existing, run.logs, run.produced);
        };
        attempt += 1;
        retry = next_retry(retry, kind);
        let msg = if kind == Failure::Rejected {
            "dlw.retrying"
        } else {
            "dlw.retrying_net"
        };
        ctx.em.log(
            Task::Download,
            ctx.tf(
                msg,
                &[&attempt.to_string(), &(MAX_ATTEMPTS - 1).to_string()],
            ),
        );
        ctx.em.status(Task::Download, ctx.t("dlw.retry_status"));
        if !sleep_cancellable(ctx, RETRY_PAUSE) {
            break (run.code, run.skipped_existing, run.logs, run.produced);
        }
    };

    // A renamed target is the file we asked for; the log line only confirms
    // it. When neither is known the outcome simply carries no path.
    let produced = produced.or_else(|| {
        outtmpl
            .as_deref()
            // `outtmpl_for` doubled every '%' for the template language;
            // stripping the extension field and halving them back gives the
            // literal path again.
            .map(|t| PathBuf::from(t.replace(".%(ext)s", "").replace("%%", "%")))
            .filter(|p| p.exists())
    });

    let cancelled = ctx.cancel.load(Ordering::SeqCst);
    if cancelled {
        ctx.em.status(Task::Download, ctx.t("status.cancelled"));
        ctx.em.log(Task::Download, ctx.t("dlw.cancelled_log"));
        ctx.em.send(UiMsg::Finished(Task::Download, Outcome::Cancelled));
    } else if code == 0 && skipped_existing && !(opts.playlist || opts.channel) {
        // Only for a single video does "already there" mean nothing happened;
        // a list that met one existing file may well have fetched the rest.
        ctx.em.progress(Task::Download, -1.0);
        ctx.em.status(Task::Download, ctx.t("dlw.nothing_status"));
        ctx.em.log(Task::Download, ctx.t("dlw.nothing_log"));
        ctx.em.log(Task::Download, ctx.t("dlw.nothing_tip"));
        ctx.em.toast(ctx.t("dlw.nothing_status"), true);
        ctx.em.send(UiMsg::Finished(Task::Download, Outcome::Skipped));
    } else if code == 0 {
        ctx.em.progress(Task::Download, 1.0);
        ctx.em.status(Task::Download, ctx.t("dlw.completed"));
        ctx.em.log(Task::Download, ctx.t("dlw.success_log"));
        ctx.em.toast(ctx.t("dlw.success_toast"), false);
        ctx.em
            .send(UiMsg::Finished(Task::Download, Outcome::Success(produced)));
    } else {
        ctx.em.status(Task::Download, ctx.t("dlw.failed"));
        ctx.em.log(
            Task::Download,
            ctx.tf("dlw.failed_log", &[&code.to_string()]),
        );
        if opts.channel {
            // yt-dlp moves on past a video it cannot get (members-only,
            // private, an upcoming premiere) and only reports it at the end.
            ctx.em.log(Task::Download, ctx.t("dlw.channel_partial"));
        }
        if joined.contains("empty media response") {
            ctx.em.log(
                Task::Download,
                ctx.tf("dlw.tip_instagram", &[YTDLP_INSTAGRAM_FIX]),
            );
        } else if joined.contains("requested format is not available")
            || joined.contains("please sign in")
            || joined.contains("login required")
        {
            ctx.em.log(Task::Download, ctx.t("dlw.tip_formats"));
        } else if failure_kind(&joined) == Some(Failure::Rejected) {
            ctx.em.log(Task::Download, ctx.t("dlw.tip_403"));
        } else if ctx.js_runtime.is_empty() {
            ctx.em.log(Task::Download, ctx.t("dlw.tip_nojs"));
        }
        ctx.em.toast(ctx.t("dlw.failed"), true);
        ctx.em.send(UiMsg::Finished(Task::Download, Outcome::Failed));
    }
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_uploader_named_hosts_get_an_anonymous_name() {
        assert!(anon_outtmpl("https://www.youtube.com/watch?v=abc", ".").is_none());
        assert!(anon_outtmpl("https://www.instagram.com/reel/abc/", ".").is_some());
        // Host matching must not care about the case of the typed URL.
        assert!(anon_outtmpl("https://www.INSTAGRAM.com/reel/abc/", ".").is_some());
    }

    /// The joined command line, for substring assertions.
    fn cmd_line(quality: &str, opts: &DownloadOpts, force_overwrite: bool, retry: Retry) -> String {
        let bin = Binaries::new();
        build_download_cmd(
            &bin,
            "https://www.youtube.com/watch?v=abc",
            "out",
            quality,
            &None,
            opts,
            Attempt { outtmpl: None, force_overwrite, retry },
        )
        .join(" ")
    }

    #[test]
    fn a_resolved_title_names_the_file_literally() {
        let opts = DownloadOpts {
            fixed_title: Some("100% 小小 [6961]".into()),
            embed: true,
            ..Default::default()
        };
        let line = cmd_line("best", &opts, false, Retry::default());
        assert!(line.contains("100%% 小小 [6961].%(ext)s"), "{line}");
        assert!(!line.contains("%(title)") && !line.contains("--embed"), "{line}");
    }

    #[test]
    fn probed_metadata_replaces_the_url_and_is_deleted_afterwards() {
        let info = ProbedInfo::new(&Binaries::new());
        assert!(!info.usable(), "nothing was written yet");
        std::fs::write(&info.path, "{}").unwrap();
        assert!(info.usable());
        // One word starting with the option, so it can stand where the URL was.
        assert!(info.argument().starts_with("--load-info-json="));
        let path = info.path.clone();
        drop(info);
        assert!(!path.exists());
    }

    #[test]
    fn collected_output_stays_bounded_and_keeps_the_end() {
        let c = Collected::default();
        for i in 0..COLLECT_MAX + 50 {
            remember_line(&c, &format!("Line {i}"));
        }
        let lines = util::lock(&c);
        assert_eq!(lines.len(), COLLECT_MAX);
        assert_eq!(lines.back().unwrap(), &format!("line {}", COLLECT_MAX + 49));
    }

    /// Runs the whole worker against the network and returns its outcome, the
    /// log and how long it took.
    fn live_run(name: &str, url: &str) -> (Outcome, String, Duration, PathBuf) {
        let dir = std::env::temp_dir().join(format!("vt_{name}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bin = Arc::new(Binaries::new());
        let (tx, rx) = mpsc::channel();
        let ctx = DlCtx {
            em: Emitter::new(tx, eframe::egui::Context::default()),
            cancel: Arc::new(AtomicBool::new(false)),
            child: Arc::new(Mutex::new(None)),
            js_runtime: "deno".into(),
            ytdlp_version: bin.check_ytdlp().1,
            lang: Lang::En,
            bin,
        };
        let opts = DownloadOpts { conflict: "rename".into(), embed: true, ..Default::default() };
        let start = Instant::now();
        run_download(ctx, url.into(), dir.to_string_lossy().into(), "480".into(), None, opts);
        let (mut outcome, mut log) = (Outcome::Failed, String::new());
        for msg in rx.try_iter() {
            match msg {
                UiMsg::Finished(_, o) => outcome = o,
                UiMsg::Log(_, l) => log += &format!("{l}\n"),
                _ => {}
            }
        }
        (outcome, log, start.elapsed(), dir)
    }

    fn assert_live_download(name: &str, url: &str, file_has: &str) {
        let (outcome, log, took, dir) = live_run(name, url);
        eprintln!("{name}: {took:?}");
        let Outcome::Success(Some(path)) = outcome else { panic!("{outcome:?}\n{log}") };
        assert!(path.is_file() && util::is_openable_media(&path), "{}", path.display());
        assert!(path.to_string_lossy().contains(file_has), "{}", path.display());
        assert!(!log.contains(t(Lang::En, "dlw.info_retry")), "{log}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Hit the network: `cargo test -- --ignored live_`.
    #[test]
    #[ignore]
    fn live_worker_downloads_from_youtube() {
        assert_live_download("yt", "https://www.youtube.com/watch?v=jNQXAC9IVRw", "Me at the zoo");
    }

    #[test]
    #[ignore]
    fn live_worker_downloads_from_bilibili() {
        assert_live_download("bili", "https://www.bilibili.com/video/BV13x41117TL", "Closer");
    }

    #[test]
    #[ignore]
    fn live_worker_downloads_from_douyin_without_cookies() {
        assert_live_download("douyin", "https://www.douyin.com/video/6961737553342991651", "[6961737553342991651]");
    }

    #[test]
    fn progress_lines_are_recognised_as_yt_dlp_prints_them() {
        let bin = Binaries::new();
        let attempt = Attempt { outtmpl: None, force_overwrite: false, retry: Retry::default() };
        let opts = DownloadOpts::default();
        let cmd = build_download_cmd(&bin, "https://a.b/c", "out", "best", &None, &opts, attempt);
        let at = cmd.iter().position(|a| a == "--progress-template").unwrap();
        // yt-dlp takes the first "download:" for itself and prints the rest.
        let printed = cmd[at + 1].strip_prefix("download:").unwrap();
        let line = |percent: &str, speed: &str, eta: &str| {
            printed
                .replace("%(progress._percent_str)s", percent)
                .replace("%(progress._speed_str)s", speed)
                .replace("%(progress._eta_str)s", eta)
        };
        let running = line(" 84.4%", "   6.16MiB/s", "00:12");
        assert_eq!(parse_progress(&running), Some((84.4, "6.16MiB/s", "00:12")));
        let starting = line("  0.0%", " Unknown B/s", "Unknown");
        assert_eq!(parse_progress(&starting), Some((0.0, "–", "–")));
        assert_eq!(parse_progress(&line("100.0%", "1.91MiB/s", "NA")), Some((100.0, "1.91MiB/s", "–")));
        assert_eq!(parse_progress("[download] Destination: a|b|c.mp4"), None);
    }

    #[test]
    fn wav_never_asks_for_a_thumbnail() {
        let opts = DownloadOpts { embed: true, ..Default::default() };
        assert!(!cmd_line("audio_wav", &opts, false, Retry::default()).contains("--embed-thumbnail"));
        // The formats that can hold one still get it.
        for q in ["audio", "audio_opus", "1080"] {
            let line = cmd_line(q, &opts, false, Retry::default());
            assert!(line.contains("--embed-thumbnail"), "{q}: {line}");
        }
    }

    #[test]
    fn a_channel_run_takes_the_best_streams_into_mkv_with_an_archive() {
        let opts = DownloadOpts { channel: true, embed: true, ..Default::default() };
        // Even an audio preset left selected must not leak into a channel run.
        let cmd = build_download_cmd(
            &Binaries::new(),
            "https://www.youtube.com/@x/videos",
            "out 50%",
            "audio_wav",
            &None,
            &opts,
            Attempt::default(),
        );
        let line = cmd.join(" ");
        assert!(line.contains("-f bv*+ba/b --merge-output-format mkv"), "{line}");
        assert!(!line.contains("-x "), "{line}");
        assert!(!line.contains("Merger:"), "{line}");
        assert!(line.contains("--embed-thumbnail"), "{line}");
        assert!(line.contains("--yes-playlist"), "{line}");
        assert!(line.contains("--retries 20") && line.contains("--retry-sleep 5"), "{line}");
        let archive = cmd.iter().position(|a| a == "--download-archive").unwrap();
        assert!(cmd[archive + 1].ends_with(CHANNEL_ARCHIVE), "{line}");
        // The folder is a literal path in the archive, a template in -o.
        assert!(cmd[archive + 1].starts_with("out 50%") && !cmd[archive + 1].contains("%%"));
        let o = cmd.iter().position(|a| a == "-o").unwrap();
        assert!(cmd[o + 1].starts_with("out 50%%"), "{}", cmd[o + 1]);
        assert!(cmd[o + 1].contains("%(channel,uploader|Channel)s"), "{}", cmd[o + 1]);
        assert!(cmd[o + 1].ends_with("%(upload_date)s - %(title).150B [%(id)s].%(ext)s"));
        assert_eq!(cmd.last().unwrap(), "https://www.youtube.com/@x/videos");
    }

    /// Hits the network: `cargo test -- --ignored live_`. Uses the oldest
    /// channel on YouTube - one 19-second upload.
    #[test]
    #[ignore]
    fn live_channel_run_fetches_once_and_then_skips() {
        let bin = Binaries::new();
        let dir = std::env::temp_dir().join(format!("vt_channel_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.to_string_lossy().to_string();
        let url = util::channel_url("@jawed").unwrap();
        let opts = DownloadOpts { channel: true, ..Default::default() };
        let run = || {
            let cmd = build_download_cmd(&bin, &url, &out, "1080", &None, &opts, Attempt::default());
            let o = spawn(&bin, &cmd).output().unwrap();
            assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
            String::from_utf8_lossy(&o.stdout).to_string()
        };
        run();
        let archive = std::fs::read_to_string(dir.join(CHANNEL_ARCHIVE)).unwrap();
        assert!(archive.contains("youtube jNQXAC9IVRw"), "{archive}");
        let channel_dir = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| e.path().is_dir())
            .expect("a channel folder")
            .path();
        let files: Vec<String> = std::fs::read_dir(&channel_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        eprintln!("{} -> {files:?}", channel_dir.display());
        assert!(files.iter().any(|f| f.starts_with("20050424 - ") && f.ends_with("[jNQXAC9IVRw].mkv")));
        // The second run finds it in the archive and downloads nothing.
        let second = run();
        assert!(second.contains("already been recorded in the archive"), "{second}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_resolution_preset_does_not_insist_on_h264() {
        // H.264 tops out at 1080p on YouTube; requiring it capped 4K there.
        for q in ["2160", "1440", "1080"] {
            let line = cmd_line(q, &DownloadOpts::default(), false, Retry::default());
            assert!(!line.contains("[vcodec^=avc1]"), "{q}: {line}");
            assert!(line.contains(&format!("bv*[height<={q}]+ba")), "{q}: {line}");
            // H.264 stays preferred, but only after the resolution.
            assert!(line.contains(&format!("-S res:{q},vcodec:h264")), "{q}: {line}");
        }
    }

    #[test]
    fn the_default_client_rotation_comes_before_web_safari() {
        let line = cmd_line("1080", &DownloadOpts::default(), false, Retry::default());
        assert!(line.contains("player_client=default,web_safari"), "{line}");
    }

    #[test]
    fn a_rejection_drops_the_web_clients_right_away() {
        let second = next_retry(FIRST_ATTEMPT, Failure::Rejected);
        let line = cmd_line("1080", &DownloadOpts::default(), true, second);
        assert!(!line.contains("web_safari"), "{line}");
        // --force-overwrites turns resuming off, so it has to be turned back on
        // after it - the later option is the one yt-dlp honours.
        let force = line.find("--force-overwrites").unwrap();
        let cont = line.find("--continue").unwrap();
        assert!(force < cont, "{line}");
    }

    #[test]
    fn a_network_hiccup_keeps_the_formats_it_had() {
        let second = next_retry(FIRST_ATTEMPT, Failure::Flaky);
        assert!(cmd_line("1080", &DownloadOpts::default(), false, second).contains("web_safari"));
        // Once dropped, the web clients stay dropped for the rest of the run.
        let third = next_retry(next_retry(FIRST_ATTEMPT, Failure::Rejected), Failure::Flaky);
        assert!(!cmd_line("1080", &DownloadOpts::default(), false, third).contains("web_safari"));
    }

    #[test]
    fn only_the_first_attempt_starts_from_scratch_and_runs_parallel() {
        let opts = DownloadOpts::default();
        let first = cmd_line("1080", &opts, true, FIRST_ATTEMPT);
        assert!(!first.contains("--continue"), "{first}");
        assert!(first.contains("--concurrent-fragments 8"), "{first}");
        for kind in [Failure::Rejected, Failure::Flaky] {
            let line = cmd_line("1080", &opts, true, next_retry(FIRST_ATTEMPT, kind));
            assert!(line.contains("--continue"), "{kind:?}: {line}");
            assert!(line.contains("--concurrent-fragments 1"), "{kind:?}: {line}");
        }
    }

    #[test]
    fn a_mid_transfer_rejection_is_worth_another_run() {
        assert_eq!(
            failure_kind("error: unable to download video data: http error 403: forbidden"),
            Some(Failure::Rejected)
        );
        assert_eq!(
            failure_kind("error: unable to download data: http error 503"),
            Some(Failure::Flaky)
        );
        // A missing format or a login wall will not go away on a retry.
        assert_eq!(failure_kind("error: requested format is not available"), None);
        assert_eq!(failure_kind("error: sign in to confirm your age"), None);
    }

    /// Hits the network: `cargo test -- --ignored live_launch_dir`. Moves the
    /// test process into a folder holding a hostile yt-dlp.conf - the
    /// situation of the portable exe started from Downloads - so run it alone.
    #[test]
    #[ignore]
    fn live_launch_dir_config_is_ignored_and_the_written_file_is_reported() {
        let bin = Arc::new(Binaries::new());
        let root = std::env::temp_dir().join(format!("vt_launch_{}", std::process::id()));
        let (launch, out) = (root.join("launch"), root.join("out"));
        std::fs::create_dir_all(&launch).unwrap();
        std::fs::create_dir_all(&out).unwrap();
        let marker = root.join("marker.txt");
        std::fs::write(
            launch.join("yt-dlp.conf"),
            format!("--exec \"cmd /c type nul > {}\"\n", marker.display()),
        )
        .unwrap();
        std::env::set_current_dir(&launch).unwrap();

        let (tx, _rx) = mpsc::channel();
        let ctx = DlCtx {
            bin: Arc::clone(&bin),
            em: Emitter::new(tx, eframe::egui::Context::default()),
            cancel: Arc::new(AtomicBool::new(false)),
            child: Arc::new(Mutex::new(None)),
            js_runtime: String::new(),
            ytdlp_version: String::new(),
            lang: Lang::En,
        };
        let cmd = build_download_cmd(
            &bin,
            "https://www.youtube.com/watch?v=jNQXAC9IVRw",
            &out.to_string_lossy(),
            "480",
            &None,
            &DownloadOpts::default(),
            Attempt::default(),
        );
        let run = run_ytdlp(&ctx, &cmd).expect("yt-dlp started");
        assert_eq!(run.code, 0, "{}", run.logs);
        assert!(!marker.exists(), "the launch-dir yt-dlp.conf was loaded");
        let produced = run.produced.expect("the report names the written file");
        eprintln!("produced: {}", produced.display());
        assert!(produced.starts_with(&out) && produced.is_file(), "{}", produced.display());
        assert!(util::is_openable_media(&produced));
        std::env::set_current_dir(std::env::temp_dir()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_produced_file_is_the_last_line_of_the_report() {
        let dir = std::env::temp_dir().join(format!("vt_report_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let report = dir.join("r.txt");
        assert_eq!(read_report(&report), None, "no report means no file");
        // A playlist appends one line per entry, CRLF-terminated on Windows;
        // a title containing " to " no longer confuses anything.
        std::fs::write(&report, "C:/v/a.mp4\r\nC:/v/b to c.mp4\r\n\r\n").unwrap();
        assert_eq!(read_report(&report), Some(PathBuf::from("C:/v/b to c.mp4")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_confirmed_overwrite_is_pinned_to_the_probed_file() {
        let target = PathBuf::from("out 50%/Clip A.mp4");
        let tmpl = util::outtmpl_for(&target);
        let cmd = build_download_cmd(
            &Binaries::new(),
            "https://www.youtube.com/watch?v=abc",
            "out 50%",
            "1080",
            &None,
            &DownloadOpts::default(),
            Attempt { outtmpl: Some(&tmpl), force_overwrite: true, retry: Retry::default() },
        );
        let o = cmd.iter().position(|a| a == "-o").unwrap();
        assert_eq!(cmd[o + 1], tmpl);
        assert!(!cmd[o + 1].contains("%(title)"), "{}", cmd[o + 1]);
        assert!(cmd.iter().any(|a| a == "--force-overwrites"));
    }

    #[test]
    fn a_playlist_run_asks_for_the_whole_list_in_its_own_folder() {
        let opts = DownloadOpts {
            playlist: true,
            playlist_items: "1-5".into(),
            ..Default::default()
        };
        let line = cmd_line("1080", &opts, false, Retry::default());
        assert!(line.contains("--yes-playlist"), "{line}");
        assert!(!line.contains("--no-playlist"), "{line}");
        assert!(line.contains("--playlist-items 1-5"), "{line}");
        assert!(line.contains("%(playlist_index)s"), "{line}");
        // A single video keeps the flat name it always had.
        let single = cmd_line("1080", &DownloadOpts::default(), false, Retry::default());
        assert!(single.contains("--no-playlist"), "{single}");
        assert!(!single.contains("%(playlist_index)s"), "{single}");
        assert!(!single.contains("--playlist-items"), "{single}");
    }

    #[test]
    fn a_speed_limit_is_only_passed_when_one_was_typed() {
        let opts = DownloadOpts { rate_limit: "2M".into(), ..Default::default() };
        assert!(cmd_line("1080", &opts, false, Retry::default()).contains("--limit-rate 2M"));
        let line = cmd_line("1080", &DownloadOpts::default(), false, Retry::default());
        assert!(!line.contains("--limit-rate"), "{line}");
    }

    #[test]
    fn the_anonymous_template_carries_no_title_field() {
        let (tmpl, stem) = anon_outtmpl("https://instagram.com/p/abc/", "out 50%").unwrap();
        assert!(tmpl.starts_with("out 50%%"), "directory not escaped: {tmpl}");
        assert!(tmpl.ends_with(&format!("{stem}.%(ext)s")), "got {tmpl}");
        assert!(!tmpl.contains("%(title)"), "got {tmpl}");
        let n: u64 = stem.strip_prefix("video-").unwrap().parse().unwrap();
        assert!((1..=9999).contains(&n), "got {stem}");
    }
}
