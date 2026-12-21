use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::SystemTime;

use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params};

use crate::account::{db_dir, db_name, secure_key};
use crate::media;
use crate::model::{Media, Message, MsgKind, Room, RoomKind, SearchHit, System, SystemKind};
use crate::watermark::{Watermarks, membership};
use crate::{Account, Error, Result};

/// A private copy of the database plus an open connection to it. The copy is deleted on drop.
pub struct Snapshot {
    conn: Connection, // dropped before `_copy`
    me: i64,
    hide_business: bool,
    /// Per room, parsed on first use.
    watermarks: RefCell<HashMap<i64, Option<Watermarks>>>,
    _copy: Option<Copy>,
}

struct Copy(PathBuf);

impl Copy {
    fn remove(&self) {
        for suffix in ["", "-wal", "-shm", "-journal"] {
            let _ = std::fs::remove_file(with_suffix(&self.0, suffix));
        }
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        self.remove();
    }
}

fn with_suffix(p: &Path, suffix: &str) -> PathBuf {
    let mut s = OsString::from(p);
    s.push(suffix);
    s.into()
}

fn stamp(p: &Path) -> Result<Option<(u64, SystemTime)>> {
    match std::fs::metadata(p) {
        Ok(m) => Ok(Some((m.len(), m.modified()?))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

#[cfg(target_os = "macos")]
fn clone_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let c =
        |p: &Path| std::ffi::CString::new(p.as_os_str().as_bytes()).map_err(std::io::Error::other);
    let (s, d) = (c(src)?, c(dst)?);
    // SAFETY: both are valid NUL-terminated paths.
    if unsafe { libc::clonefile(s.as_ptr(), d.as_ptr(), 0) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(not(target_os = "macos"))]
fn clone_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::copy(src, dst).map(|_| ())
}

/// Reads the copy once so later page reads hit the OS cache (a fresh clone starts cold).
fn warm(p: &Path) -> std::io::Result<()> {
    use std::io::Read;
    let mut f = std::fs::File::open(p)?;
    let mut buf = vec![0u8; 4 << 20];
    while f.read(&mut buf)? > 0 {}
    Ok(())
}

static SEQ: AtomicU64 = AtomicU64::new(0);

/// Business/channel rooms (type 2) are added unless hidden.
const ROOM_FILTER: &str = "r.hidden = 0 AND r.type NOT IN (2, 9999, 10001)";
const ROOM_FILTER_WITH_BUSINESS: &str = "r.hidden = 0 AND r.type NOT IN (9999, 10001)";
const MSG_COLS: &str = "m.chatId, m.logId, m.authorId, m.type, m.message, m.attachment,
    CAST(m.sentAt AS INTEGER), m.revision, m.extra";
/// Placeholder rows without content.
const SKIP_TYPES: &str = "1999, 18383";
const DELETED: i64 = 16384;
/// Feed (0) and call (51) rows, also when deleted; not used for room previews.
const NOTICE_TYPES: &str = "0, 51, 16384, 16435";

impl Snapshot {
    /// Clones the database (and `-wal`/`-shm`) into `tmp_dir` (same volume) and opens the copy.
    pub fn open(data_dir: &Path, acc: &Account, tmp_dir: &Path) -> Result<Snapshot> {
        let src = db_dir(data_dir).join(db_name(acc.user_id, &acc.uuid));
        let wal = with_suffix(&src, "-wal");
        let copy = Copy(tmp_dir.join(format!(
            "peek-{}-{}.db",
            std::process::id(),
            SEQ.fetch_add(1, Relaxed)
        )));
        let mut consistent = false;
        for _ in 0..3 {
            copy.remove();
            let before = (stamp(&src)?, stamp(&wal)?);
            if before.0.is_none() {
                return Err(Error::DbNotFound);
            }
            clone_file(&src, &copy.0)?;
            for suffix in ["-wal", "-shm"] {
                match clone_file(&with_suffix(&src, suffix), &with_suffix(&copy.0, suffix)) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
                    _ => {}
                }
            }
            if (stamp(&src)?, stamp(&wal)?) == before {
                consistent = true;
                break;
            }
        }
        if !consistent {
            return Err(Error::Busy);
        }
        warm(&copy.0)?;
        let conn = Connection::open_with_flags(
            &copy.0,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        conn.execute_batch("PRAGMA cipher_default_compatibility = 3;")?;
        conn.pragma_update(None, "key", secure_key(acc.user_id, &acc.uuid))?;
        conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| {
            r.get::<_, i64>(0)
        })
        .map_err(|_| Error::WrongKey)?;
        conn.execute_batch(
            "PRAGMA query_only = 1; PRAGMA cache_size = -65536; PRAGMA temp_store = memory;",
        )?;
        Ok(Snapshot {
            conn,
            me: acc.user_id as i64,
            hide_business: true,
            watermarks: RefCell::default(),
            _copy: Some(copy),
        })
    }

    /// KakaoTalk for Windows: copies the account's databases, loads them into memory in the Mac
    /// layout and deletes the copies (`tmp_dir` must be empty and private).
    /// `keep` is a file in the app's own data folder for originals of recently deleted messages.
    pub fn open_win(acc: &crate::WinAccount, tmp_dir: &Path, keep: &Path) -> Result<Snapshot> {
        crate::win::open(acc, tmp_dir, keep)
    }

    pub(crate) fn in_memory(conn: Connection, me: i64) -> Snapshot {
        Snapshot {
            conn,
            me,
            hide_business: true,
            watermarks: RefCell::default(),
            _copy: None,
        }
    }

    /// Whether business/channel rooms are left out of rooms, search and deleted (default true).
    pub fn set_hide_business(&mut self, hide: bool) {
        self.hide_business = hide;
    }

    fn room_filter(&self) -> &'static str {
        if self.hide_business {
            ROOM_FILTER
        } else {
            ROOM_FILTER_WITH_BUSINESS
        }
    }

    /// Highest logId of every room (visible or not).
    pub fn last_log_ids(&self) -> Result<HashMap<i64, i64>> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT chatId, max(logId) FROM NTChatMessage GROUP BY chatId")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Messages of visible rooms with a logId above `after[chatId]` (0 for rooms not in `after`),
    /// at most `limit` per room, oldest first within a room.
    pub fn messages_after(&self, after: &HashMap<i64, i64>, limit: u32) -> Result<Vec<SearchHit>> {
        let last = self.last_log_ids()?;
        let mut out = Vec::new();
        for room in self.rooms()? {
            let from = after.get(&room.chat_id).copied().unwrap_or(0);
            if last.get(&room.chat_id).is_none_or(|&l| l <= from) {
                continue;
            }
            for message in self.page(room.chat_id, ">", "ASC", from, limit)? {
                out.push(SearchHit {
                    room: room.clone(),
                    message,
                });
            }
        }
        Ok(out)
    }

    /// Visible rooms, most recent first.
    pub fn rooms(&self) -> Result<Vec<Room>> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT r.chatId, r.type, r.linkId, coalesce(r.chatName, ''), r.countOfNewMessage,
                    r.activeMembersCount, r.directChatMemberUserId, r.displayMemberIds,
                    CAST(coalesce(r.lastUpdatedAt, 0) AS INTEGER), coalesce(r.imageUrl, ''),
                    coalesce(o.linkName, ''), coalesce(o.linkImageUrl, ''), coalesce(o.userId, 0)
             FROM NTChatRoom r LEFT JOIN NTOpenLink o ON r.linkId > 0 AND o.linkId = r.linkId
             WHERE {}
               AND EXISTS (SELECT 1 FROM NTChatMessage m WHERE m.chatId = r.chatId AND m.type NOT IN ({SKIP_TYPES}))",
            self.room_filter()
        ))?;
        let raws = stmt
            .query_map([], |r| {
                Ok(RawRoom {
                    chat_id: r.get(0)?,
                    typ: r.get(1)?,
                    link_id: r.get(2)?,
                    chat_name: r.get(3)?,
                    unread: r.get(4)?,
                    active: r.get(5)?,
                    direct_id: r.get(6)?,
                    members: r
                        .get::<_, Option<Vec<u8>>>(7)?
                        .and_then(|b| plist::from_bytes::<Vec<i64>>(&b).ok())
                        .unwrap_or_default(),
                    updated_at: r.get(8)?,
                    image_url: r.get(9)?,
                    link_name: r.get(10)?,
                    link_image: r.get(11)?,
                    link_owner: r.get(12)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut users = HashMap::new();
        let mut rooms = raws
            .into_iter()
            .map(|raw| self.room(raw, &mut users))
            .collect::<Result<Vec<_>>>()?;
        rooms.sort_by(|a, b| b.last_at.cmp(&a.last_at).then(b.chat_id.cmp(&a.chat_id)));
        Ok(rooms)
    }

    /// Up to `limit` messages before `before_log_id` (or the latest), oldest first.
    pub fn messages(
        &self,
        chat_id: i64,
        before_log_id: Option<i64>,
        limit: u32,
    ) -> Result<Vec<Message>> {
        let mut out = self.page(
            chat_id,
            "<",
            "DESC",
            before_log_id.unwrap_or(i64::MAX),
            limit,
        )?;
        out.reverse();
        Ok(out)
    }

    /// About `limit` messages centred on `log_id`, oldest first.
    pub fn messages_around(&self, chat_id: i64, log_id: i64, limit: u32) -> Result<Vec<Message>> {
        let mut out = self.page(chat_id, "<", "DESC", log_id, limit / 2)?;
        out.reverse();
        out.extend(self.page(chat_id, ">=", "ASC", log_id, limit - limit / 2)?);
        Ok(out)
    }

    /// Deleted messages in all visible rooms, newest first.
    pub fn deleted(&self, limit: u32) -> Result<Vec<SearchHit>> {
        self.hits(
            &format!("m.type >= {DELETED} AND m.type NOT IN ({SKIP_TYPES})"),
            params![limit],
        )
    }

    /// Messages whose text contains `query` (case-insensitive for ASCII), newest first.
    pub fn search(&self, query: &str, limit: u32) -> Result<Vec<SearchHit>> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        let pattern = format!(
            "%{}%",
            query
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        );
        // Feed (0) and call (51) rows hold JSON, not text.
        self.hits(
            &format!(
                "m.message LIKE ?2 ESCAPE '\\' AND m.type NOT IN (0, 51, {SKIP_TYPES}, {}, {})",
                DELETED,
                DELETED + 51
            ),
            params![limit, pattern],
        )
    }

    fn page(
        &self,
        chat_id: i64,
        cmp: &str,
        order: &str,
        bound: i64,
        limit: u32,
    ) -> Result<Vec<Message>> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {MSG_COLS}, r.linkId, r.lastSeenLogId FROM NTChatMessage m,
                (SELECT linkId, lastSeenLogId FROM NTChatRoom WHERE chatId = ?1 ORDER BY linkId LIMIT 1) r
             WHERE m.chatId = ?1 AND m.logId {cmp} ?2 AND m.type NOT IN ({SKIP_TYPES})
             ORDER BY m.logId {order} LIMIT ?3"
        ))?;
        let raws = stmt
            .query_map(params![chat_id, bound, limit], RawMsg::from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        let mut users = HashMap::new();
        raws.into_iter()
            .map(|raw| self.message(raw, &mut users))
            .collect()
    }

    /// `?1` is the limit; `cond` may use `?2`.
    fn hits(&self, cond: &str, params: impl rusqlite::Params) -> Result<Vec<SearchHit>> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {MSG_COLS}, r.linkId, r.lastSeenLogId
             FROM NTChatMessage m JOIN NTChatRoom r ON r.chatId = m.chatId
             WHERE {} AND {cond}
             ORDER BY m.sentAt DESC, m.logId DESC LIMIT ?1",
            self.room_filter()
        ))?;
        let raws = stmt
            .query_map(params, RawMsg::from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        if raws.is_empty() {
            return Ok(Vec::new());
        }
        let rooms: HashMap<i64, Room> = self.rooms()?.into_iter().map(|r| (r.chat_id, r)).collect();
        let mut users = HashMap::new();
        let mut out = Vec::with_capacity(raws.len());
        for raw in raws {
            if let Some(room) = rooms.get(&raw.chat_id) {
                out.push(SearchHit {
                    room: room.clone(),
                    message: self.message(raw, &mut users)?,
                });
            }
        }
        Ok(out)
    }

    fn user(&self, cache: &mut Users, user_id: i64, link_id: i64) -> Result<Option<User>> {
        if let Some(u) = cache.get(&(user_id, link_id)) {
            return Ok(u.clone());
        }
        let mut stmt = self.conn.prepare_cached(
            "SELECT coalesce(friendNickName, ''), coalesce(nickName, ''), coalesce(displayName, ''),
                    coalesce(profileImageUrl, '')
             FROM NTUser WHERE userId = ?1 AND linkId = ?2",
        )?;
        let mut rows = stmt.query(params![user_id, link_id])?;
        let u = match rows.next()? {
            Some(r) => {
                let names: [String; 3] = [r.get(0)?, r.get(1)?, r.get(2)?];
                Some(User {
                    name: names
                        .into_iter()
                        .find(|n| !n.is_empty())
                        .unwrap_or_default(),
                    avatar: r.get(3)?,
                })
            }
            None => None,
        };
        cache.insert((user_id, link_id), u.clone());
        Ok(u)
    }

    fn room(&self, raw: RawRoom, users: &mut Users) -> Result<Room> {
        let kind = match raw.typ {
            0 | 2 => RoomKind::Direct,
            3 | 4 => RoomKind::Open,
            5 => RoomKind::Memo,
            _ => RoomKind::Group,
        };
        let peer_id = if raw.direct_id != 0 {
            Some(raw.direct_id)
        } else {
            raw.members.first().copied()
        };
        // Open 1:1 rooms on my own link are titled after the other person.
        let peer = match (raw.typ, peer_id) {
            (0 | 2, Some(id)) => self.user(users, id, 0)?,
            (3, Some(id)) if raw.link_owner == self.me => self.user(users, id, raw.link_id)?,
            _ => None,
        };
        let name = |u: &Option<User>| u.as_ref().map(|u| u.name.clone()).unwrap_or_default();
        let url = |u: &Option<User>| {
            u.as_ref()
                .map(|u| u.avatar.clone())
                .filter(|a| !a.is_empty())
        };
        let me = if raw.typ == 5 {
            self.user(users, self.me, 0)?
        } else {
            None
        };
        let mut members = Vec::new();
        if raw.typ == 1 {
            for &id in &raw.members {
                members.push(self.user(users, id, 0)?);
            }
        }
        let first_nonempty = |c: &[String]| {
            c.iter()
                .find(|s| !s.is_empty())
                .cloned()
                .unwrap_or_default()
        };

        let title = first_nonempty(&[
            raw.chat_name,
            match raw.typ {
                0 | 2 | 3 => name(&peer),
                1 => members
                    .iter()
                    .map(name)
                    .filter(|n| !n.is_empty())
                    .collect::<Vec<_>>()
                    .join(", "),
                5 => name(&me),
                _ => String::new(),
            },
            raw.link_name,
        ]);
        let avatars: Vec<String> = match raw.typ {
            0 | 2 | 3 => url(&peer).into_iter().collect(),
            1 => members.iter().filter_map(url).take(4).collect(),
            5 => url(&me).into_iter().collect(),
            _ => Vec::new(),
        };
        let avatars = match (avatars.is_empty(), raw.typ) {
            (true, 3 | 4) => [raw.image_url, raw.link_image]
                .into_iter()
                .filter(|s| !s.is_empty())
                .take(1)
                .collect(),
            _ => avatars,
        };

        let last_sent: i64 = self
            .conn
            .prepare_cached(&format!(
                "SELECT coalesce(CAST(m.sentAt AS INTEGER), 0) FROM NTChatMessage m
                 WHERE m.chatId = ?1 AND m.type NOT IN ({SKIP_TYPES}) ORDER BY m.logId DESC LIMIT 1"
            ))?
            .query(params![raw.chat_id])?
            .next()?
            .map(|r| r.get(0))
            .transpose()?
            .unwrap_or(0);
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {MSG_COLS}, 0, 0 FROM NTChatMessage m
             WHERE m.chatId = ?1 AND m.type NOT IN ({SKIP_TYPES}, {NOTICE_TYPES})
             ORDER BY m.logId DESC LIMIT 1"
        ))?;
        let last = stmt
            .query(params![raw.chat_id])?
            .next()?
            .map(RawMsg::from_row)
            .transpose()?;
        // Rooms with only notices show an empty preview.
        let (last_snippet, last_snippet_kind) = match &last {
            Some(m) => {
                let c = Content::of(m);
                (c.snippet(), c.kind)
            }
            None => (String::new(), MsgKind::System),
        };

        Ok(Room {
            chat_id: raw.chat_id,
            kind,
            title,
            member_count: if matches!(raw.typ, 1 | 4) {
                raw.active.max(0) as u32
            } else {
                0
            },
            unread: raw.unread.max(0) as u32,
            last_snippet,
            last_snippet_kind,
            last_deleted: last.as_ref().is_some_and(|m| m.typ >= DELETED),
            last_at: last_sent.max(raw.updated_at),
            avatars,
        })
    }

    /// Members' read positions in a room, minus members who left (see the feed rows).
    fn load_watermarks(&self, chat_id: i64) -> Result<Option<Watermarks>> {
        let row = self
            .conn
            .prepare_cached(
                "SELECT watermarkKeys, watermarkValues, lastSeenLogId, coalesce(activeMembersCount, 0)
                 FROM NTChatRoom WHERE chatId = ?1 ORDER BY linkId LIMIT 1",
            )?
            .query_row(params![chat_id], |r| {
                Ok((
                    r.get::<_, Option<Vec<u8>>>(0)?,
                    r.get::<_, Option<Vec<u8>>>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })
            .optional()?;
        let Some((Some(keys), Some(values), last_seen, active)) = row else {
            return Ok(None);
        };
        let mut left = HashSet::new();
        let mut stmt = self.conn.prepare_cached(
            "SELECT message FROM NTChatMessage WHERE chatId = ?1 AND type = 0 ORDER BY logId",
        )?;
        for json in stmt.query_map(params![chat_id], |r| r.get::<_, Option<String>>(0))? {
            for (id, present) in membership(json?.as_deref().unwrap_or_default()) {
                if present {
                    left.remove(&id);
                } else {
                    left.insert(id);
                }
            }
        }
        Ok(Watermarks::parse(
            &keys, &values, self.me, last_seen, &left, active,
        ))
    }

    /// How many members (me included) have not read this message; `None` for notices,
    /// deleted rows and rooms without read positions.
    fn unread_count(&self, raw: &RawMsg, kind: MsgKind) -> Result<Option<u32>> {
        if kind == MsgKind::System || raw.typ >= DELETED {
            return Ok(None);
        }
        if !self.watermarks.borrow().contains_key(&raw.chat_id) {
            let w = self.load_watermarks(raw.chat_id)?;
            self.watermarks.borrow_mut().insert(raw.chat_id, w);
        }
        Ok(self.watermarks.borrow()[&raw.chat_id]
            .as_ref()
            .map(|w| w.unread(raw.log_id, raw.author_id)))
    }

    fn message(&self, raw: RawMsg, users: &mut Users) -> Result<Message> {
        let user = self.user(users, raw.author_id, raw.link_id)?;
        let mine = raw.author_id == self.me;
        let c = Content::of(&raw);
        let system = match (c.kind, raw.message.as_deref().and_then(feed)) {
            (MsgKind::System, Some(f)) => {
                let mut name = |p: Person| -> Result<String> {
                    Ok(if p.nick.is_empty() {
                        self.user(users, p.id, raw.link_id)?
                            .map(|u| u.name)
                            .unwrap_or_default()
                    } else {
                        p.nick
                    })
                };
                let actor = f.actor.map(&mut name).transpose()?;
                let names = f.names.into_iter().map(name).collect::<Result<_>>()?;
                Some(System {
                    kind: f.kind,
                    actor,
                    names,
                })
            }
            _ => None,
        };
        let unread = self.unread_count(&raw, c.kind)?;
        let edited = raw.revision > 0;
        let original = if edited {
            raw.extra.as_deref().and_then(edit_original)
        } else {
            None
        };
        Ok(Message {
            log_id: raw.log_id,
            chat_id: raw.chat_id,
            author_id: raw.author_id,
            author_name: user.as_ref().map(|u| u.name.clone()).unwrap_or_default(),
            author_avatar: user.map(|u| u.avatar).filter(|a| !a.is_empty()),
            mine,
            kind: c.kind,
            text: c.text,
            file_name: c.file_name,
            reply_to: c.reply_to,
            media: c.media,
            emoticon: c.emoticon,
            silent: c.silent,
            system,
            sent_at: raw.sent_at,
            edited,
            original,
            deleted: raw.typ >= DELETED,
            unread_by_me: !mine && raw.log_id > raw.last_seen,
            unread,
        })
    }
}

type Users = HashMap<(i64, i64), Option<User>>;

#[derive(Clone)]
struct User {
    name: String,
    avatar: String,
}

struct RawRoom {
    chat_id: i64,
    typ: i64,
    link_id: i64,
    chat_name: String,
    unread: i64,
    active: i64,
    direct_id: i64,
    members: Vec<i64>,
    updated_at: i64,
    image_url: String,
    link_name: String,
    link_image: String,
    link_owner: i64,
}

struct RawMsg {
    chat_id: i64,
    log_id: i64,
    author_id: i64,
    typ: i64,
    message: Option<String>,
    attachment: Option<String>,
    sent_at: i64,
    revision: i64,
    extra: Option<String>,
    link_id: i64,
    last_seen: i64,
}

impl RawMsg {
    fn from_row(r: &Row) -> rusqlite::Result<RawMsg> {
        Ok(RawMsg {
            chat_id: r.get(0)?,
            log_id: r.get(1)?,
            author_id: r.get(2)?,
            typ: r.get(3)?,
            message: r.get(4)?,
            attachment: r.get(5)?,
            sent_at: r.get::<_, Option<i64>>(6)?.unwrap_or(0),
            revision: r.get::<_, Option<i64>>(7)?.unwrap_or(0),
            extra: r.get(8)?,
            link_id: r.get(9)?,
            last_seen: r.get(10)?,
        })
    }
}

struct Person {
    id: i64,
    nick: String,
}

struct Feed {
    kind: SystemKind,
    actor: Option<Person>,
    names: Vec<Person>,
}

/// Parses a feed row's JSON. `None` for hidden rows (e.g. quiet leave, delete/edit markers).
fn feed(json: &str) -> Option<Feed> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    if v["hidden"] == true {
        return None;
    }
    let person = |p: &serde_json::Value| {
        Some(Person {
            id: p.get("userId")?.as_i64()?,
            nick: p["nickName"].as_str().unwrap_or_default().to_owned(),
        })
    };
    let members = || {
        v["members"]
            .as_array()
            .map(|a| a.iter().filter_map(person).collect())
            .unwrap_or_default()
    };
    let member = || person(&v["member"]).into_iter().collect();
    let (kind, actor, names) = match v["feedType"].as_i64()? {
        1 => (SystemKind::Invite, person(&v["inviter"]), members()),
        2 if v["kicked"] == true => (SystemKind::Kicked, None, member()),
        2 => (SystemKind::Leave, None, member()),
        4 => (SystemKind::Join, None, members()),
        6 => (SystemKind::Kicked, None, member()),
        _ => (SystemKind::Other, None, Vec::new()),
    };
    Some(Feed { kind, actor, names })
}

/// Original text kept by KakaoTalk in `extra.modifyHistory.initMessage`.
fn edit_original(extra: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(extra).ok()?;
    v["modifyHistory"]["initMessage"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

struct Content {
    kind: MsgKind,
    text: String,
    file_name: Option<String>,
    reply_to: Option<String>,
    media: Option<Media>,
    emoticon: Option<String>,
    silent: bool,
}

impl Content {
    fn of(m: &RawMsg) -> Content {
        let base = if m.typ >= DELETED {
            m.typ - DELETED
        } else {
            m.typ
        };
        let kind = match base {
            0 => MsgKind::System,
            1 => MsgKind::Text,
            2 | 27 => MsgKind::Photo,
            3 => MsgKind::Video,
            12 | 20 | 25 => MsgKind::Emoticon,
            18 => MsgKind::File,
            26 => MsgKind::Reply,
            _ => MsgKind::Other,
        };
        let a: serde_json::Value = m
            .attachment
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();
        let attach = |key: &str| a.get(key)?.as_str().map(str::to_owned);
        Content {
            kind,
            // Call rows (51) carry connection JSON in `message`.
            text: if base == 51 {
                String::new()
            } else {
                m.message.clone().unwrap_or_default()
            },
            file_name: if kind == MsgKind::File {
                attach("name")
            } else {
                None
            },
            reply_to: if kind == MsgKind::Reply {
                attach("src_message")
            } else {
                None
            },
            media: media::media(base, &a, m.sent_at),
            emoticon: if kind == MsgKind::Emoticon {
                media::emoticon(&a)
            } else {
                None
            },
            silent: a["silence"] == true,
        }
    }

    fn snippet(&self) -> String {
        let s = match self.kind {
            MsgKind::System => "",
            MsgKind::File if self.text.is_empty() => self.file_name.as_deref().unwrap_or(""),
            _ => &self.text,
        };
        s.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(100)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(typ: i64, attachment: Option<&str>) -> RawMsg {
        RawMsg {
            chat_id: 1,
            log_id: 1,
            author_id: 1,
            typ,
            message: Some("x".into()),
            attachment: attachment.map(str::to_owned),
            sent_at: 0,
            revision: 0,
            extra: None,
            link_id: 0,
            last_seen: 0,
        }
    }

    #[test]
    fn feed_kinds() {
        let f = |s: &str| {
            feed(s).map(|f| {
                let nick = |p: Person| format!("{}:{}", p.id, p.nick);
                (
                    f.kind,
                    f.actor.map(nick),
                    f.names.into_iter().map(nick).collect::<Vec<_>>(),
                )
            })
        };
        assert_eq!(
            f(
                r#"{"feedType":1,"inviter":{"userId":1,"nickName":"A"},"members":[{"userId":2,"nickName":"B"},{"userId":3,"nickName":""}],"byLink":false}"#
            ),
            Some((
                SystemKind::Invite,
                Some("1:A".into()),
                vec!["2:B".into(), "3:".into()]
            ))
        );
        assert_eq!(
            f(r#"{"feedType":2,"member":{"userId":2,"nickName":"B"}}"#),
            Some((SystemKind::Leave, None, vec!["2:B".into()]))
        );
        assert_eq!(
            f(r#"{"feedType":2,"member":{"userId":2,"nickName":"B"},"kicked":true}"#)
                .unwrap()
                .0,
            SystemKind::Kicked
        );
        assert_eq!(
            f(r#"{"feedType":2,"member":{"userId":2},"hidden":true}"#),
            None
        );
        assert_eq!(
            f(r#"{"feedType":4,"members":[{"userId":2,"nickName":"B"}]}"#),
            Some((SystemKind::Join, None, vec!["2:B".into()]))
        );
        assert_eq!(
            f(r#"{"feedType":6,"member":{"userId":2,"nickName":"B"}}"#)
                .unwrap()
                .0,
            SystemKind::Kicked
        );
        assert_eq!(f(r#"{"feedType":14,"logId":5,"hidden":true}"#), None);
        assert_eq!(
            f(r#"{"feedType":26,"coverType":"x","hidden":false}"#),
            Some((SystemKind::Other, None, vec![]))
        );
        assert_eq!(f("not json"), None);
    }

    #[test]
    fn edit_original_from_extra() {
        assert_eq!(
            edit_original(r#"{"modifyHistory":{"initMessage":"before"}}"#),
            Some("before".into())
        );
        assert_eq!(
            edit_original(r#"{"modifyHistory":{"initMessage":"before","lastMessage":"prev","lastRevision":1}}"#),
            Some("before".into())
        );
        assert_eq!(edit_original(r#"{"modifyHistory":{"initMessage":""}}"#), None);
        assert_eq!(edit_original(r#"{"byHost":false}"#), None);
        assert_eq!(edit_original("not json"), None);
    }

    #[test]
    fn silent_from_attachment() {
        let silent = |typ, a| Content::of(&raw(typ, a)).silent;
        assert!(silent(1, Some(r#"{"silence":true}"#)));
        assert!(silent(DELETED + 2, Some(r#"{"silence":true,"w":1}"#)));
        assert!(!silent(1, Some(r#"{"silence":false}"#)));
        assert!(!silent(1, Some(r#"{"silence":"true"}"#)));
        assert!(!silent(1, Some("not json")));
        assert!(!silent(1, None));
    }
}
