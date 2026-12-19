use serde_json::Value;

use crate::model::Media;

/// Signed CDN URLs carry their own `expires`; values this far past sending are not real deadlines.
const MAX_LIFETIME: i64 = 10 * 365 * 86400;
const EMOTICON_BASE: &str = "https://item.kakaocdn.net/dw/";

fn strs(a: &Value, key: &str) -> Vec<String> {
    match a.get(key) {
        Some(Value::String(s)) if !s.is_empty() => vec![s.clone()],
        Some(Value::Array(v)) => v
            .iter()
            .filter_map(|s| s.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

fn dim(a: &Value, key: &str) -> Option<u32> {
    let v = a.get(key)?;
    v.as_array()
        .map_or(Some(v), |l| l.first())?
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
}

fn url_expires(url: &str) -> Option<i64> {
    url.split_once('?')?
        .1
        .split('&')
        .find_map(|kv| kv.strip_prefix("expires=")?.parse().ok())
}

/// Photo (2), multi-photo (27) and video (3) attachments. `base` is the type without the deleted flag.
pub(crate) fn media(base: i64, a: &Value, sent_at: i64) -> Option<Media> {
    let (thumbs, full, w, h) = match base {
        2 => (strs(a, "thumbnailUrl"), strs(a, "url"), "w", "h"),
        27 => (strs(a, "thumbnailUrls"), strs(a, "imageUrls"), "wl", "hl"),
        3 => (Vec::new(), strs(a, "url"), "w", "h"),
        _ => return None,
    };
    if thumbs.is_empty() && full.is_empty() {
        return None;
    }
    let attach_expire = a.get("expire").and_then(Value::as_i64).map(|ms| ms / 1000);
    let signed = thumbs.iter().chain(&full).find_map(|u| url_expires(u));
    let signed = signed.map(|e| {
        if e - sent_at > MAX_LIFETIME {
            sent_at
        } else {
            e
        }
    });
    Some(Media {
        thumbs,
        full,
        width: dim(a, w),
        height: dim(a, h),
        expires_at: [signed, attach_expire].into_iter().flatten().min(),
    })
}

/// Still image URL for an emoticon. Animated items (`.webp`) are not plain images on the CDN,
/// so their static `thum_` PNG is used instead.
pub(crate) fn emoticon(a: &Value) -> Option<String> {
    let path = a.get("path")?.as_str()?;
    if path.contains('/') || path.contains('?') {
        return None;
    }
    if path.ends_with(".png") {
        return Some(format!("{EMOTICON_BASE}{path}"));
    }
    let (item, rest) = path.split_once(".emot_")?;
    let (num, _) = rest.split_once('.')?;
    Some(format!("{EMOTICON_BASE}{item}.thum_{num}.png"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn photo_uses_earliest_deadline() {
        let a = json!({"url": "https://c/f?credential=x&expires=1300&signature=y",
            "thumbnailUrl": "https://c/t?expires=1300&w=1", "w": 640, "h": 480, "expire": 2_000_000});
        let m = media(2, &a, 1000).unwrap();
        assert_eq!(
            (m.thumbs.len(), m.full.len(), m.width, m.height),
            (1, 1, Some(640), Some(480))
        );
        assert_eq!(m.expires_at, Some(1300));
        let a = json!({"url": "https://c/f?expires=1300", "expire": 1_200_000});
        assert_eq!(media(2, &a, 1000).unwrap().expires_at, Some(1200));
    }

    #[test]
    fn bogus_far_future_expiry_means_expired() {
        let a = json!({"url": "https://c/f?expires=99999999999", "thumbnailUrl": "https://c/t"});
        assert_eq!(media(2, &a, 1000).unwrap().expires_at, Some(1000));
        assert_eq!(
            media(2, &json!({"url": "https://c/f"}), 1000)
                .unwrap()
                .expires_at,
            None
        );
    }

    #[test]
    fn multi_photo_and_video() {
        let a = json!({"imageUrls": ["https://c/1", "https://c/2"], "thumbnailUrls": ["https://c/t1", "https://c/t2"],
            "wl": [10, 20], "hl": [30, 40]});
        let m = media(27, &a, 0).unwrap();
        assert_eq!(
            (m.thumbs.len(), m.full.len(), m.width, m.height),
            (2, 2, Some(10), Some(30))
        );
        let v = media(
            3,
            &json!({"url": "https://c/v.mp4", "w": 720, "h": 1280, "tk": "t"}),
            0,
        )
        .unwrap();
        assert!(v.thumbs.is_empty());
        assert_eq!(v.full, ["https://c/v.mp4"]);
        assert!(media(2, &json!({}), 0).is_none());
        assert!(media(1, &json!({"url": "https://c/x"}), 0).is_none());
    }

    #[test]
    fn emoticon_urls() {
        assert_eq!(
            emoticon(&json!({"path": "4412345.emot_007.png"})).unwrap(),
            "https://item.kakaocdn.net/dw/4412345.emot_007.png"
        );
        assert_eq!(
            emoticon(&json!({"path": "4412345.emot_012.webp"})).unwrap(),
            "https://item.kakaocdn.net/dw/4412345.thum_012.png"
        );
        assert!(emoticon(&json!({"path": "../x.webp"})).is_none());
        assert!(emoticon(&json!({"name": "(emoticon)"})).is_none());
    }
}
