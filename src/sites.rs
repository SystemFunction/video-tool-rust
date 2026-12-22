//! What the app knows about individual video sites.
//!
//! yt-dlp does the extracting; this module only recognises a site from its
//! host and turns the many shapes a link is shared in - an app's share text,
//! a bare video id, a feed URL with the video in a query field - into the one
//! URL yt-dlp understands.

/// A site the Download tab names when it recognises a link.
pub struct Site {
    pub name: &'static str,
    /// Registrable domains; subdomains match too.
    pub hosts: &'static [&'static str],
    /// i18n key of a hint shown under the URL field, if the site has a quirk.
    pub tip: Option<&'static str>,
}

const fn site(name: &'static str, hosts: &'static [&'static str]) -> Site {
    Site { name, hosts, tip: None }
}

pub const SITES: &[Site] = &[
    site("YouTube", &["youtube.com", "youtu.be"]),
    Site {
        name: "Bilibili",
        hosts: &["bilibili.com", "b23.tv", "bilibili.tv"],
        tip: Some("site.bilibili"),
    },
    Site {
        name: "Douyin",
        hosts: &["douyin.com", "iesdouyin.com"],
        tip: Some("site.douyin"),
    },
    site("TikTok", &["tiktok.com"]),
    site("Instagram", &["instagram.com"]),
    site("X / Twitter", &["x.com", "twitter.com"]),
    site("Facebook", &["facebook.com", "fb.watch"]),
    site("Twitch", &["twitch.tv"]),
    site("Vimeo", &["vimeo.com"]),
    site("Dailymotion", &["dailymotion.com", "dai.ly"]),
    site("Reddit", &["reddit.com", "redd.it"]),
    site("Niconico", &["nicovideo.jp", "nico.ms"]),
    site("Weibo", &["weibo.com", "weibo.cn"]),
    site("Xiaohongshu / RedNote", &["xiaohongshu.com", "xhslink.com"]),
    site("AcFun", &["acfun.cn"]),
    site("Youku", &["youku.com"]),
    site("SoundCloud", &["soundcloud.com"]),
];

/// Lowercased host of an http(s) URL, without user info and port.
pub fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#', '\\']).next()?;
    let host = authority.rsplit('@').next()?.split(':').next()?;
    (!host.is_empty()).then(|| host.to_lowercase())
}

/// True when the URL's host is one of `domains` or a subdomain of one.
///
/// Compared by label, so "notdouyin.com" and "x.com.evil.net" do not count,
/// and neither does a site that is merely named in the path or query.
pub fn host_in(url: &str, domains: &[&str]) -> bool {
    let Some(host) = host_of(url) else {
        return false;
    };
    domains.iter().any(|d| {
        host.strip_suffix(d)
            .is_some_and(|sub| sub.is_empty() || sub.ends_with('.'))
    })
}

pub fn detect(url: &str) -> Option<&'static Site> {
    SITES.iter().find(|s| host_in(url, s.hosts))
}

pub fn is_douyin(url: &str) -> bool {
    host_in(url, &["douyin.com", "iesdouyin.com"])
}

/// Turns whatever was typed or pasted into the URL to download.
///
/// Anything not recognised comes back trimmed but otherwise as typed, so the
/// caller's own URL check still decides what is acceptable.
pub fn normalize_input(text: &str) -> String {
    let text = text.trim();
    let url = find_url(text);
    if let Some(id) = douyin_video_id(&url) {
        return format!("https://www.douyin.com/video/{id}");
    }
    url
}

/// The link inside `text`: the text itself, the URL within an app's share
/// message, a known site's address without a scheme, or a Bilibili video id.
fn find_url(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let start = [lower.find("https://"), lower.find("http://")]
        .into_iter()
        .flatten()
        .min();
    match start {
        // A plain URL stays untouched, non-ASCII characters included.
        Some(0) if !text.contains(char::is_whitespace) => text.to_string(),
        // "7.43 复制打开抖音… https://v.douyin.com/abc/ 看看": the link ends at
        // the first character that cannot be part of one.
        Some(i) => text[i..]
            .chars()
            .take_while(|c| c.is_ascii_graphic() && !"\"<>".contains(*c))
            .collect(),
        None if is_bilibili_id(text) => format!("https://www.bilibili.com/video/{text}"),
        None => {
            let with_scheme = format!("https://{text}");
            let known = !text.contains(char::is_whitespace)
                && text.contains('/')
                && detect(&with_scheme).is_some();
            if known { with_scheme } else { text.to_string() }
        }
    }
}

/// "BV" followed by ten base-58 characters.
fn is_bilibili_id(text: &str) -> bool {
    text.len() == 12
        && text.starts_with("BV")
        && text.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// The numeric video id in any Douyin URL that carries one: /video/<id>,
/// /share/video/<id>, or a feed or profile page with ?modal_id=<id>.
pub fn douyin_video_id(url: &str) -> Option<String> {
    if !is_douyin(url) {
        return None;
    }
    let after = |marker: &str| {
        let tail = &url[url.find(marker)? + marker.len()..];
        let id: String = tail.chars().take_while(char::is_ascii_digit).collect();
        (id.len() >= 10).then_some(id)
    };
    after("/video/")
        .or_else(|| after("?modal_id="))
        .or_else(|| after("&modal_id="))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_are_told_apart_by_host_only() {
        let name = |u: &str| detect(u).map(|s| s.name);
        assert_eq!(name("https://www.bilibili.com/video/BV13x41117TL"), Some("Bilibili"));
        assert_eq!(name("https://b23.tv/abc"), Some("Bilibili"));
        assert_eq!(name("https://v.DOUYIN.com/abc/"), Some("Douyin"));
        assert_eq!(name("https://x.com/a/status/1"), Some("X / Twitter"));
        for other in [
            "https://notdouyin.com/video/1",
            "https://x.com.evil.net/",
            "https://example.com/?u=https://www.douyin.com/",
            "https://netflix.com/",
            "https://douyin.com@evil.net/",
            "no url",
        ] {
            assert_eq!(name(other), None, "{other}");
        }
    }

    #[test]
    fn a_link_is_found_in_every_shape_it_is_shared_in() {
        let cases = [
            ("7.43 复制打开抖音，看看 https://v.douyin.com/iAbC12/ 复制此链接", "https://v.douyin.com/iAbC12/"),
            ("【标题】https://www.bilibili.com/video/BV13x41117TL?p=2，好看", "https://www.bilibili.com/video/BV13x41117TL?p=2"),
            ("BV13x41117TL", "https://www.bilibili.com/video/BV13x41117TL"),
            ("www.bilibili.com/video/BV13x41117TL", "https://www.bilibili.com/video/BV13x41117TL"),
            ("https://www.douyin.com/discover?modal_id=6961737553342991651", "https://www.douyin.com/video/6961737553342991651"),
            ("https://www.douyin.com/user/x?a=1&modal_id=6961737553342991651", "https://www.douyin.com/video/6961737553342991651"),
            ("https://www.iesdouyin.com/share/video/6961737553342991651/?region=CN", "https://www.douyin.com/video/6961737553342991651"),
            // Left alone: ordinary URLs, and text that is no link at all.
            ("  https://example.com/ä?b=1  ", "https://example.com/ä?b=1"),
            ("hello world", "hello world"),
            ("--exec", "--exec"),
        ];
        for (typed, want) in cases {
            assert_eq!(normalize_input(typed), want, "{typed}");
        }
    }
}
