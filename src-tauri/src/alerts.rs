//! Finds what to notify about by comparing a new snapshot with the previous one.

use std::collections::{HashMap, HashSet};

use peek_core::{Message, MsgKind, Room, RoomKind, SearchHit, Snapshot};

use crate::settings::Settings;

const SILENT_TITLE: &str = "조용한 메시지";
const DELETED_TITLE: &str = "삭제된 메시지";
/// Deleted messages older than this are not announced.
const DELETED_WINDOW: i64 = 24 * 60 * 60;

/// What the previous snapshot held.
pub struct Baseline {
    last: HashMap<i64, i64>,
    deleted: HashSet<(i64, i64)>,
}

pub struct Alert {
    pub chat_id: i64,
    pub title: &'static str,
    pub body: String,
}

/// Returns the new baseline and, when there was a previous one, the alerts to show.
pub fn scan(
    snap: &Snapshot,
    prev: Option<&Baseline>,
    s: &Settings,
    locked: bool,
    now: i64,
) -> peek_core::Result<(Baseline, Vec<Alert>)> {
    let deleted: Vec<SearchHit> = if s.notify_deleted {
        snap.deleted(500)?
            .into_iter()
            .filter(|h| h.message.sent_at >= now - DELETED_WINDOW)
            .collect()
    } else {
        Vec::new()
    };
    let base = Baseline {
        last: snap.last_log_ids()?,
        deleted: deleted
            .iter()
            .map(|h| (h.room.chat_id, h.message.log_id))
            .collect(),
    };
    let Some(prev) = prev else {
        return Ok((base, Vec::new()));
    };
    let muted = |r: &Room| s.muted_rooms.contains(&r.chat_id.to_string());
    let wanted =
        |h: &SearchHit| !h.message.mine && h.message.kind != MsgKind::System && !muted(&h.room);
    let preview = s.notify_preview && !locked;
    let mut out = Vec::new();
    if s.notify_silent {
        for h in snap.messages_after(&prev.last, 20)? {
            if h.message.silent && !h.message.deleted && wanted(&h) {
                out.push(alert(&h, SILENT_TITLE, preview));
            }
        }
    }
    for h in deleted.iter().rev() {
        if !prev.deleted.contains(&(h.room.chat_id, h.message.log_id)) && wanted(h) {
            out.push(alert(h, DELETED_TITLE, preview));
        }
    }
    Ok((base, out))
}

/// Title is the event; the body's first line is `sender · room` (sender only in 1:1 rooms,
/// room only without preview), the second line the message.
fn alert(h: &SearchHit, title: &'static str, preview: bool) -> Alert {
    let (room, sender) = (h.room.title.as_str(), h.message.author_name.as_str());
    let mut who: Vec<&str> = if !preview {
        vec![room]
    } else if h.room.kind == RoomKind::Direct {
        vec![sender]
    } else {
        vec![sender, room]
    };
    who.retain(|s| !s.is_empty());
    who.dedup();
    let mut body = who.join(" · ");
    if preview {
        let text = label(&h.message);
        if !text.is_empty() {
            body = format!("{body}\n{text}");
        }
    }
    Alert {
        chat_id: h.room.chat_id,
        title,
        body: body.trim().to_owned(),
    }
}

/// A deleted message whose original never reached this computer (Windows: deleted before login).
const NO_ORIGINAL: &str = "이 PC에 원본이 없어요";

/// Same words the message list uses for media.
fn label(m: &Message) -> String {
    let text = m.text.split_whitespace().collect::<Vec<_>>().join(" ");
    match m.kind {
        MsgKind::Photo => "사진".into(),
        MsgKind::Video => "동영상".into(),
        MsgKind::Emoticon => "이모티콘".into(),
        MsgKind::File => format!("파일: {}", m.file_name.as_deref().unwrap_or(&text)),
        MsgKind::System => String::new(),
        _ if text.is_empty() && m.deleted => NO_ORIGINAL.into(),
        _ if text.is_empty() => "표시할 수 없는 메시지".into(),
        _ => text.chars().take(200).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(kind: RoomKind, room: &str, sender: &str, mk: MsgKind, text: &str) -> SearchHit {
        SearchHit {
            room: Room {
                chat_id: 9,
                kind,
                title: room.into(),
                member_count: 0,
                unread: 0,
                last_snippet: String::new(),
                last_snippet_kind: MsgKind::Text,
                last_deleted: false,
                last_at: 0,
                avatars: vec![],
            },
            message: Message {
                log_id: 1,
                chat_id: 9,
                author_id: 2,
                author_name: sender.into(),
                author_avatar: None,
                mine: false,
                kind: mk,
                text: text.into(),
                file_name: None,
                reply_to: None,
                media: None,
                emoticon: None,
                silent: true,
                system: None,
                sent_at: 0,
                edited: false,
                original: None,
                deleted: false,
                unread_by_me: true,
                unread: None,
            },
        }
    }

    #[test]
    fn composition() {
        let g = hit(RoomKind::Group, "Class", "Jay", MsgKind::Text, "see\n you");
        let a = alert(&g, SILENT_TITLE, true);
        assert_eq!(
            (a.title, a.body.as_str()),
            (SILENT_TITLE, "Jay · Class\nsee you")
        );
        assert_eq!(alert(&g, SILENT_TITLE, false).body, "Class");
        let d = hit(RoomKind::Direct, "Kim", "Kim", MsgKind::Photo, "");
        assert_eq!(alert(&d, DELETED_TITLE, true).body, "Kim\n사진");
        let o = hit(RoomKind::Open, "Kim", "Kim", MsgKind::Text, "hi");
        assert_eq!(alert(&o, SILENT_TITLE, true).body, "Kim\nhi");
    }
}
