//! Finds the media behind a Douyin link without a login or cookies.
//!
//! yt-dlp's own extractor needs "fresh cookies" for every Douyin video. The
//! page Douyin serves for shared links carries the same data openly, so it is
//! read here and yt-dlp is handed the media URL it names. Whenever anything
//! about that page is not as expected the caller falls back to yt-dlp.

use std::time::Duration;

use serde_json::Value;
use ureq::ResponseExt;

use crate::sites;

/// The share page is only served to phones.
const MOBILE_UA: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) \
                         AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1";

pub struct Media {
    pub url: String,
    pub title: String,
    pub id: String,
}

/// Loads a page and returns the address it finally came from with its text.
fn get(url: &str) -> Result<(String, String), String> {
    let mut resp = ureq::get(url)
        .header("User-Agent", MOBILE_UA)
        .config()
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .call()
        .map_err(|e| e.to_string())?;
    let final_url = resp.get_uri().to_string();
    let text = resp.body_mut().read_to_string().map_err(|e| e.to_string())?;
    Ok((final_url, text))
}

/// Resolves a Douyin link, short links included, to its video file.
pub fn resolve(url: &str, quality: &str) -> Result<Media, String> {
    let id = match sites::douyin_video_id(url) {
        Some(id) => id,
        None => {
            // http short links are upgraded; `https_only` would refuse them.
            let https = url.replacen("http://", "https://", 1);
            sites::douyin_video_id(&get(&https)?.0).ok_or("the link does not lead to a video")?
        }
    };
    let (_, page) = get(&format!("https://www.iesdouyin.com/share/video/{id}/"))?;
    parse_share_page(&page, &id, quality)
}

fn parse_share_page(page: &str, id: &str, quality: &str) -> Result<Media, String> {
    const MARKER: &str = "window._ROUTER_DATA";
    let tail = page
        .find(MARKER)
        .map(|i| &page[i + MARKER.len()..])
        .ok_or("the share page carries no video data")?;
    let json = tail.split("</script>").next().unwrap_or("");
    let json = json.trim_start_matches([' ', '=']).trim_end_matches([' ', ';', '\n']);
    let data: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let item = data["loaderData"]
        .as_object()
        .into_iter()
        .flat_map(|pages| pages.values())
        .filter_map(|p| p["videoInfoRes"]["item_list"].as_array())
        .flatten()
        .find(|i| i["aweme_id"].as_str() == Some(id))
        .ok_or("the video is private or was removed")?;
    if item["images"].as_array().is_some_and(|i| !i.is_empty()) {
        return Err("this post is a picture gallery, not a video".into());
    }
    // The key goes into a URL, so only the characters it is made of pass.
    let key = item["video"]["play_addr"]["uri"]
        .as_str()
        .filter(|k| {
            !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        })
        .ok_or("the share page names no video file")?;
    let ratio = match quality {
        "480" => "540p",
        "720" => "720p",
        _ => "1080p",
    };
    Ok(Media {
        url: format!("https://www.douyin.com/aweme/v1/play/?video_id={key}&ratio={ratio}&line=0"),
        title: item["desc"].as_str().unwrap_or_default().trim().to_string(),
        id: id.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(item: &str) -> String {
        format!(
            "<script>window._ROUTER_DATA = {{\"loaderData\":{{\"layout\":null,\"video_(id)/page\":\
             {{\"videoInfoRes\":{{\"item_list\":[{item}]}}}}}}}}</script><p>"
        )
    }

    #[test]
    fn the_share_page_yields_title_and_media_url() {
        let p = page(r#"{"aweme_id":"6961","desc":" 小小 ","images":null,"video":{"play_addr":{"uri":"v03_a-1"}}}"#);
        let m = parse_share_page(&p, "6961", "best").unwrap();
        assert_eq!(m.title, "小小");
        assert_eq!(m.url, "https://www.douyin.com/aweme/v1/play/?video_id=v03_a-1&ratio=1080p&line=0");
        assert!(parse_share_page(&p, "6961", "720").unwrap().url.contains("ratio=720p"));
        assert!(parse_share_page(&p, "1234", "best").is_err(), "another video's data");
    }

    #[test]
    fn anything_unexpected_is_an_error_not_a_url() {
        for item in [
            r#"{"aweme_id":"6961","video":{"play_addr":{"uri":"x&evil=1"}}}"#,
            r#"{"aweme_id":"6961","video":{}}"#,
            r#"{"aweme_id":"6961","images":[{}],"video":{"play_addr":{"uri":"abc"}}}"#,
        ] {
            assert!(parse_share_page(&page(item), "6961", "best").is_err(), "{item}");
        }
        assert!(parse_share_page("<html>captcha</html>", "6961", "best").is_err());
    }

    /// Hits the network: `cargo test -- --ignored live_`.
    #[test]
    #[ignore]
    fn live_douyin_video_resolves_without_cookies() {
        let m = resolve("https://www.douyin.com/video/6961737553342991651", "best").unwrap();
        assert!(!m.title.is_empty());
        let resp = ureq::get(&m.url).header("Range", "bytes=0-99").call().unwrap();
        let kind = resp.headers().get("content-type").unwrap().to_str().unwrap().to_string();
        assert!(kind.starts_with("video/"), "{kind}");
    }
}
