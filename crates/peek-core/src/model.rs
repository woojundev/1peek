use serde::{Serialize, Serializer};

/// i64 ids are sent as strings (JS number precision).
fn as_str<S: Serializer>(v: &i64, s: S) -> Result<S::Ok, S::Error> {
    s.collect_str(v)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RoomKind {
    Direct,
    Group,
    Open,
    Memo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MsgKind {
    Text,
    Photo,
    Video,
    Emoticon,
    File,
    Reply,
    System,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Room {
    #[serde(serialize_with = "as_str")]
    pub chat_id: i64,
    pub kind: RoomKind,
    pub title: String,
    pub member_count: u32,
    pub unread: u32,
    pub last_snippet: String,
    pub last_snippet_kind: MsgKind,
    /// The previewed message was deleted (its snippet is the original, or empty when unknown).
    pub last_deleted: bool,
    pub last_at: i64,
    pub avatars: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    #[serde(serialize_with = "as_str")]
    pub log_id: i64,
    #[serde(serialize_with = "as_str")]
    pub chat_id: i64,
    #[serde(serialize_with = "as_str")]
    pub author_id: i64,
    pub author_name: String,
    pub author_avatar: Option<String>,
    pub mine: bool,
    pub kind: MsgKind,
    /// Body text. Raw feed JSON for `System`; may be empty for media.
    pub text: String,
    pub file_name: Option<String>,
    pub reply_to: Option<String>,
    /// Photo, multi-photo or video (`thumbs` is empty for video).
    pub media: Option<Media>,
    /// Still image URL for emoticon kinds.
    pub emoticon: Option<String>,
    /// Sent with the sender's "silent" option (no notification).
    pub silent: bool,
    /// Feed notice for `System` rows; `None` when the row is hidden.
    pub system: Option<System>,
    pub sent_at: i64,
    /// Edited after sending; `text` is the latest revision.
    pub edited: bool,
    /// Text before the first edit, when this device has it.
    pub original: Option<String>,
    pub deleted: bool,
    pub unread_by_me: bool,
    /// Members (me included) who have not read it, as the sender's app shows next to it.
    /// `None` for notices, deleted rows and rooms without read positions.
    pub unread: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SystemKind {
    Invite,
    Leave,
    Kicked,
    Join,
    Other,
}

/// `actor` invited `names` / `names` left, were kicked or joined.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct System {
    pub kind: SystemKind,
    pub actor: Option<String>,
    pub names: Vec<String>,
}

/// CDN URLs stop working at `expires_at` (unix seconds), usually 3 days after sending.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Media {
    pub thumbs: Vec<String>,
    pub full: Vec<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub expires_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub room: Room,
    pub message: Message,
}
