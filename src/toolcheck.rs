//! Looks up the newest yt-dlp, FFmpeg and Deno releases on every start.
//!
//! This only reports. Nothing is downloaded or replaced here - installing
//! stays a deliberate click in the Setup tab.

use std::thread;
use std::time::Duration;

use ureq::ResponseExt;

use crate::binaries::latest_ffmpeg_build;
use crate::consts::{DENO_MIN_SAFE, FFMPEG_MIN_SAFE, YTDLP_MIN_SAFE};
use crate::types::BinaryStatus;
use crate::{update, util};

/// FFmpeg-Builds rebuilds FFmpeg daily under an unchanged version number. Only a build
/// this much older than the current one is worth mentioning.
const STALE_BUILD_DAYS: i64 = 30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    YtDlp,
    Ffmpeg,
    Deno,
}

impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Tool::YtDlp => "yt-dlp",
            Tool::Ffmpeg => "FFmpeg",
            Tool::Deno => "Deno",
        }
    }
}

/// Newest published versions; `None` where the lookup failed.
#[derive(Clone, Default, Debug)]
pub struct Latest {
    pub ytdlp: Option<String>,
    /// Release branch ("9.1") and build day ("20261221").
    pub ffmpeg: Option<(String, String)>,
    pub deno: Option<String>,
}

impl Latest {
    pub fn complete(&self) -> bool {
        self.ytdlp.is_some() && self.ffmpeg.is_some() && self.deno.is_some()
    }
}

/// What the check found out about one installed tool.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Notice {
    pub tool: Tool,
    /// The newer version, when there is one.
    pub newer: Option<String>,
    /// The installed version has publicly known security holes.
    pub vulnerable: bool,
}

/// Asks for all three at once; the slowest answer sets the pace.
pub fn fetch(channel: &str) -> Latest {
    let repo = match channel {
        "nightly" => "yt-dlp/yt-dlp-nightly-builds",
        "master" => "yt-dlp/yt-dlp-master-builds",
        _ => "yt-dlp/yt-dlp",
    };
    thread::scope(|s| {
        let ytdlp = s.spawn(|| latest_tag(repo));
        let ffmpeg = s.spawn(|| latest_ffmpeg_build().ok());
        let deno = s.spawn(|| latest_tag("denoland/deno"));
        Latest {
            ytdlp: ytdlp.join().ok().flatten(),
            ffmpeg: ffmpeg.join().ok().flatten(),
            deno: deno.join().ok().flatten(),
        }
    })
}

/// The tag "releases/latest" redirects to. Unlike the API this has no hourly
/// limit that frequent restarts could run into.
fn latest_tag(repo: &str) -> Option<String> {
    let resp = ureq::head(format!("https://github.com/{repo}/releases/latest"))
        .config()
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .call()
        .ok()?;
    let tag = resp.get_uri().path().split_once("/releases/tag/")?.1;
    let tag = tag.trim_start_matches('v');
    let sane = tag.starts_with(|c: char| c.is_ascii_digit())
        && tag.len() <= 32
        && tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    sane.then(|| tag.to_string())
}

/// Release number and build day in FFmpeg's version text.
///
/// "n9.1-55-g7b14643730-20261221" is ([9, 1], "20261221"); "8.1.2-full_build"
/// is ([8, 1, 2], none). A development snapshot ("N-12345-g...") has no
/// release number.
fn ffmpeg_version(text: &str) -> (Vec<u64>, Option<&str>) {
    let head = text.strip_prefix('n').unwrap_or(text);
    let head = head.split(['-', '_', '+', ' ']).next().unwrap_or("");
    let number = if head.starts_with(|c: char| c.is_ascii_digit()) {
        util::parse_version(head)
    } else {
        Vec::new()
    };
    let day = text
        .rsplit('-')
        .next()
        .filter(|d| d.len() == 8 && d.starts_with("20") && d.bytes().all(|b| b.is_ascii_digit()));
    (number, day)
}

/// Rough day count of a "YYYYMMDD" date - exact enough to tell a month.
fn day_number(day: &str) -> Option<i64> {
    let n: i64 = day.parse().ok()?;
    Some(n / 10_000 * 365 + n / 100 % 100 * 30 + n % 100)
}

fn newer_ffmpeg(installed: &str, latest: &(String, String)) -> Option<String> {
    let (number, day) = ffmpeg_version(installed);
    let (branch, built) = latest;
    let want = util::parse_version(branch);
    let have: Vec<u64> = number.iter().copied().take(2).collect();
    if !have.is_empty() && have < want {
        return Some(branch.clone());
    }
    let age = day_number(built)? - day_number(day?)?;
    (age > STALE_BUILD_DAYS)
        .then(|| format!("{branch} ({}-{}-{})", &built[..4], &built[4..6], &built[6..]))
}

fn below(installed: &[u64], minimum: &str) -> bool {
    installed.len() >= 2 && installed < util::parse_version(minimum).as_slice()
}

/// Compares what is installed with what was found; silent about tools that
/// are missing, since the Setup tab already says so.
pub fn notices(status: &BinaryStatus, latest: &Latest) -> Vec<Notice> {
    let mut out = Vec::new();
    let mut add = |tool, newer: Option<String>, vulnerable| {
        if newer.is_some() || vulnerable {
            out.push(Notice { tool, newer, vulnerable });
        }
    };
    if status.ytdlp_ok {
        let v = &status.ytdlp_version;
        let newer = latest.ytdlp.clone().filter(|l| update::is_newer(l, v));
        add(Tool::YtDlp, newer, util::ytdlp_older_than(v, YTDLP_MIN_SAFE));
    }
    if status.ffmpeg_ok {
        let v = &status.ffmpeg_version;
        let newer = latest.ffmpeg.as_ref().and_then(|l| newer_ffmpeg(v, l));
        add(Tool::Ffmpeg, newer, below(&ffmpeg_version(v).0, FFMPEG_MIN_SAFE));
    }
    // Node may stand in for Deno; its version says nothing about Deno's.
    if let Some(v) = status.deno_version.strip_prefix("deno ") {
        let v = v.split_whitespace().next().unwrap_or("");
        let newer = latest.deno.clone().filter(|l| update::is_newer(l, v));
        add(Tool::Deno, newer, below(&util::parse_version(v), DENO_MIN_SAFE));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(ytdlp: &str, ffmpeg: &str, deno: &str) -> BinaryStatus {
        BinaryStatus {
            ytdlp_ok: true,
            ytdlp_version: ytdlp.into(),
            ffmpeg_ok: true,
            ffmpeg_version: ffmpeg.into(),
            deno_ok: true,
            deno_version: deno.into(),
            ..Default::default()
        }
    }

    fn latest() -> Latest {
        Latest {
            ytdlp: Some("2026.12.12".into()),
            ffmpeg: Some(("9.1".into(), "20261221".into())),
            deno: Some("2.9.9".into()),
        }
    }

    #[test]
    fn current_tools_raise_no_notice() {
        let s = status("2026.12.12", "n9.1-55-g7b14643730-20261220", "deno 2.9.9 (stable, x86_64)");
        assert_eq!(notices(&s, &latest()), vec![]);
        // A nightly ahead of the stable release is not outdated, a runtime
        // that is not Deno is not compared, and offline means no claims.
        let s = status("2026.12.20.1234", "n9.1-1-gabc-20261221", "node v22.1.0");
        assert_eq!(notices(&s, &latest()), vec![]);
        let s = status("2026.08.01", "9.0", "deno 2.9.5");
        assert_eq!(notices(&s, &Latest::default()), vec![]);
    }

    #[test]
    fn outdated_tools_name_the_newer_version() {
        let s = status("2026.11.01", "n9.0-3-gabc-20261220", "deno 2.9.5 (stable)");
        let got: Vec<_> = notices(&s, &latest()).into_iter().map(|n| (n.newer.unwrap(), n.vulnerable)).collect();
        assert_eq!(
            got,
            [("2026.12.12".to_string(), false), ("9.1".to_string(), false), ("2.9.9".to_string(), false)]
        );
        // Same version number, but a build from two months earlier.
        let s = status("2026.12.12", "n9.1-1-gabc-20261015", "");
        assert_eq!(notices(&s, &latest())[0].newer.as_deref(), Some("9.1 (2026-12-21)"));
    }

    #[test]
    fn versions_with_known_holes_are_flagged_even_offline() {
        let flagged = |s: &BinaryStatus| {
            notices(s, &Latest::default()).iter().map(|n| n.tool).collect::<Vec<_>>()
        };
        let old = status("2026.06.09", "8.1.2-full_build", "deno 2.8.0");
        assert_eq!(flagged(&old), [Tool::YtDlp, Tool::Ffmpeg, Tool::Deno]);
        assert_eq!(flagged(&status("2026.07.04", "8.1.3", "deno 2.8.1")), []);
        // No release number to judge by.
        assert_eq!(flagged(&status("2026.07.04", "N-123-gabc-20261221", "")), []);
    }

    /// Hits the network: `cargo test -- --ignored live_`.
    #[test]
    #[ignore]
    fn live_latest_versions_are_found() {
        for channel in ["stable", "nightly", "master"] {
            let l = fetch(channel);
            eprintln!("{channel}: {l:?}");
            assert!(l.complete(), "{l:?}");
        }
    }
}
