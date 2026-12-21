//! KakaoTalk for Windows. Every database file has its own SQLCipher 4 raw key, wrapped in the
//! account's `appstate.dat` under a key derived from the account's server-issued recipe, this PC
//! and `profile.dat`. The recipe is never written to disk, so it is read once from the running
//! app's memory (`read_recipe`) and kept by the caller.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use aes::cipher::{Array, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
use aes::{Aes128, Aes256};
use base64::Engine;
use hmac::{Hmac, Mac};
use rusqlite::{Connection, OpenFlags, params};
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};

use crate::snapshot::Snapshot;
use crate::{Error, Result};

/// Logged-in account on Windows. `Debug` never shows the values.
#[derive(Clone, PartialEq, Eq)]
pub struct WinAccount {
    /// `%LOCALAPPDATA%\Kakao\Talk\users\<40 hex>`
    pub dir: PathBuf,
    pub recipe: [u8; 32],
    /// `device_key` of this PC.
    pub device: String,
}

impl fmt::Debug for WinAccount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WinAccount")
            .field("dir", &"<redacted>")
            .field("recipe", &"<redacted>")
            .field("device", &"<redacted>")
            .finish()
    }
}

const DEVICE_SEED: &[u8] = b"88ac0ad1fce39846dac8a313513d85a2";

/// The client's device id from the registry values under `DeviceInfo\<Last>`:
/// base64(SHA-512(AES-128-CBC(zero IV, PKCS#7, "sys_uuid|hdd_model|hdd_serial"))).
pub fn device_key(sys_uuid: &str, hdd_model: &str, hdd_serial: &str) -> String {
    // CryptDeriveKey(SHA-1 → AES-128) of the seed.
    let mut pad = [0x36u8; 64];
    for (p, b) in pad.iter_mut().zip(Sha1::digest(DEVICE_SEED)) {
        *p ^= b;
    }
    let aes = Aes128::new_from_slice(&Sha1::digest(pad)[..16]).expect("16-byte key");
    let mut data = format!("{sys_uuid}|{hdd_model}|{hdd_serial}").into_bytes();
    let n = 16 - data.len() % 16;
    data.extend(std::iter::repeat_n(n as u8, n));
    let mut prev = [0u8; 16];
    for chunk in data.chunks_mut(16) {
        let mut b = [0u8; 16];
        for (i, x) in b.iter_mut().enumerate() {
            *x = chunk[i] ^ prev[i];
        }
        let mut block = Array::from(b);
        aes.encrypt_block(&mut block);
        chunk.copy_from_slice(&block);
        prev.copy_from_slice(&block);
    }
    base64::engine::general_purpose::STANDARD.encode(Sha512::digest(&data))
}

fn hmac256(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut m = Hmac::<Sha256>::new_from_slice(key).expect("any key length");
    for p in parts {
        m.update(p);
    }
    m.finalize().into_bytes().into()
}

/// RFC 3394 AES-256 key unwrap; `None` when the integrity check fails.
fn unwrap_key(kek: &[u8; 32], wrapped: &[u8]) -> Option<Vec<u8>> {
    if wrapped.len() < 24 || !wrapped.len().is_multiple_of(8) {
        return None;
    }
    let aes = Aes256::new_from_slice(kek).ok()?;
    let n = wrapped.len() / 8 - 1;
    let mut a = u64::from_be_bytes(wrapped[..8].try_into().ok()?);
    let mut r: Vec<[u8; 8]> = wrapped[8..]
        .chunks(8)
        .map(|c| c.try_into().unwrap())
        .collect();
    for j in (0..6).rev() {
        for i in (1..=n).rev() {
            let mut b = [0u8; 16];
            b[..8].copy_from_slice(&(a ^ (n * j + i) as u64).to_be_bytes());
            b[8..].copy_from_slice(&r[i - 1]);
            let mut block = Array::from(b);
            aes.decrypt_block(&mut block);
            a = u64::from_be_bytes(block[..8].try_into().unwrap());
            r[i - 1].copy_from_slice(&block[8..]);
        }
    }
    (a == 0xA6A6_A6A6_A6A6_A6A6).then(|| r.concat())
}

/// The account's root key from `profile.dat`, or `None` when `recipe`/`device` don't fit.
pub fn profile_key(profile: &[u8], recipe: &[u8; 32], device: &str) -> Option<[u8; 32]> {
    let kek = hmac256(recipe, &[device.as_bytes(), b"ikm-wrap"]);
    unwrap_key(&kek, profile)?.try_into().ok()
}

/// `appstate.dat`: CBOR map of `info_prefix`, `salt` and `wrapped_dek_map` ([path, key] pairs),
/// byte strings stored as arrays of small integers.
struct AppState {
    prefix: Vec<u8>,
    salt: Vec<u8>,
    wrapped: Vec<(String, Vec<u8>)>,
}

enum Cbor {
    Uint(u64),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<Cbor>),
    Map(Vec<(Cbor, Cbor)>),
}

impl Cbor {
    fn bytes(&self) -> Option<Vec<u8>> {
        match self {
            Cbor::Bytes(b) => Some(b.clone()),
            Cbor::Array(a) => a
                .iter()
                .map(|v| match v {
                    Cbor::Uint(n) => u8::try_from(*n).ok(),
                    _ => None,
                })
                .collect(),
            Cbor::Text(s) => Some(s.as_bytes().to_vec()),
            _ => None,
        }
    }
}

fn cbor(b: &[u8], i: &mut usize, depth: u32) -> Option<Cbor> {
    if depth > 8 {
        return None;
    }
    let head = *b.get(*i)?;
    *i += 1;
    let mut arg = |n: usize| -> Option<u64> {
        let v = b
            .get(*i..*i + n)?
            .iter()
            .fold(0u64, |a, &x| a << 8 | x as u64);
        *i += n;
        Some(v)
    };
    let v = match head & 31 {
        x @ 0..24 => x as u64,
        24 => arg(1)?,
        25 => arg(2)?,
        26 => arg(4)?,
        27 => arg(8)?,
        _ => return None,
    };
    let len = usize::try_from(v).ok().filter(|&l| l <= b.len())?;
    Some(match head >> 5 {
        0 => Cbor::Uint(v),
        2 | 3 => {
            let s = b.get(*i..*i + len)?.to_vec();
            *i += len;
            if head >> 5 == 2 {
                Cbor::Bytes(s)
            } else {
                Cbor::Text(String::from_utf8(s).ok()?)
            }
        }
        4 => Cbor::Array(
            (0..len)
                .map(|_| cbor(b, i, depth + 1))
                .collect::<Option<_>>()?,
        ),
        5 => Cbor::Map(
            (0..len)
                .map(|_| Some((cbor(b, i, depth + 1)?, cbor(b, i, depth + 1)?)))
                .collect::<Option<_>>()?,
        ),
        _ => return None,
    })
}

impl AppState {
    fn parse(b: &[u8]) -> Option<AppState> {
        let Cbor::Map(m) = cbor(b, &mut 0, 0)? else {
            return None;
        };
        let get = |k: &str| {
            m.iter()
                .find(|(key, _)| matches!(key, Cbor::Text(t) if t == k))
                .map(|(_, v)| v)
        };
        let Cbor::Array(entries) = get("wrapped_dek_map")? else {
            return None;
        };
        let wrapped = entries
            .iter()
            .filter_map(|e| match e {
                Cbor::Array(p) if p.len() == 2 => {
                    Some((String::from_utf8(p[0].bytes()?).ok()?, p[1].bytes()?))
                }
                _ => None,
            })
            .collect();
        Some(AppState {
            prefix: get("info_prefix")?.bytes()?,
            salt: get("salt")?.bytes()?,
            wrapped,
        })
    }
}

/// Raw key of every database file, by its path relative to the account folder (`\` separated).
fn file_keys(acc: &WinAccount) -> Result<HashMap<String, [u8; 32]>> {
    let profile = read_shared(&acc.dir.join("profile.dat"))?;
    let ikm = profile_key(&profile, &acc.recipe, &acc.device).ok_or(Error::WrongKey)?;
    let state =
        AppState::parse(&read_shared(&acc.dir.join("appstate.dat"))?).ok_or(Error::WrongKey)?;
    let bound = hmac256(&acc.recipe, &[&ikm, b"entropy-bound-kek"]);
    // HKDF-SHA256(ikm = bound, salt, info = prefix + path), one block.
    let prk = hmac256(&state.salt, &[&bound]);
    Ok(state
        .wrapped
        .into_iter()
        .filter_map(|(path, w)| {
            let kek = hmac256(&prk, &[&state.prefix, path.as_bytes(), &[1]]);
            Some((path, unwrap_key(&kek, &w)?.try_into().ok()?))
        })
        .collect())
}

/// Checks that `acc` still opens its key store (reads `profile.dat` only).
pub fn verify_win(acc: &WinAccount) -> Result<()> {
    let profile = read_shared(&acc.dir.join("profile.dat"))?;
    profile_key(&profile, &acc.recipe, &acc.device)
        .map(|_| ())
        .ok_or(Error::WrongKey)
}

/// Account folders (`users\<40 hex>` with a key store), most recently used first.
pub fn account_dirs(data_dir: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<(SystemTime, PathBuf)> = std::fs::read_dir(data_dir.join("users"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("appstate.dat").is_file() && p.join("profile.dat").is_file())
        .map(|p| {
            let used = ["", "-wal"]
                .iter()
                .filter_map(|s| {
                    std::fs::metadata(p.join(format!("chat_data/chatListInfo.edb{s}")))
                        .ok()?
                        .modified()
                        .ok()
                })
                .max()
                .unwrap_or(SystemTime::UNIX_EPOCH);
            (used, p)
        })
        .collect();
    dirs.sort_by_key(|a| std::cmp::Reverse(a.0));
    dirs.into_iter().map(|(_, p)| p).collect()
}

/// Files whose size or mtime changes when new data arrives (stat them, never open).
pub fn sources(acc: &WinAccount) -> Vec<PathBuf> {
    let chat = acc.dir.join("chat_data");
    let mut out: Vec<PathBuf> = std::fs::read_dir(&chat)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(".edb") || n.ends_with(".edb-wal"))
        })
        .collect();
    out.push(acc.dir.join("talkUser.edb"));
    out.push(acc.dir.join("talkUser.edb-wal"));
    out.sort();
    out
}

/// Reads a file KakaoTalk may have open, sharing it fully so the app is never blocked.
fn read_shared(p: &Path) -> std::io::Result<Vec<u8>> {
    #[cfg(windows)]
    {
        use std::io::Read;
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE
        let mut f = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(7)
            .open(p)?;
        let mut out = Vec::new();
        f.read_to_end(&mut out)?;
        Ok(out)
    }
    #[cfg(not(windows))]
    std::fs::read(p)
}

fn stamp(p: &Path) -> Option<(u64, SystemTime)> {
    let m = std::fs::metadata(p).ok()?;
    Some((m.len(), m.modified().ok()?))
}

/// A database and its WAL read while unchanged (3 tries); `None` when the file doesn't exist.
fn read_db(src: &Path) -> Result<Option<(Vec<u8>, Vec<u8>)>> {
    let wal = suffixed(src, "-wal");
    for _ in 0..3 {
        let before = (stamp(src), stamp(&wal));
        if before.0.is_none() {
            return Ok(None);
        }
        let db = read_shared(src)?;
        let w = match read_shared(&wal) {
            Ok(w) => w,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e.into()),
        };
        if (stamp(src), stamp(&wal)) == before {
            return Ok(Some((db, w)));
        }
    }
    Err(Error::Busy)
}

fn suffixed(p: &Path, suffix: &str) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(suffix);
    s.into()
}

/// Copies written into the snapshot folder, attached one at a time as `src`.
struct Scratch<'a> {
    conn: &'a Connection,
    dir: &'a Path,
    seq: u32,
}

impl Scratch<'_> {
    /// Writes `db` (+`wal`) to a fresh file and attaches it as `alias`; detach with `done`.
    fn attach(&mut self, alias: &str, db: &[u8], wal: &[u8], key: &[u8; 32]) -> Result<PathBuf> {
        self.seq += 1;
        let p = self.dir.join(format!("w{}.db", self.seq));
        std::fs::write(&p, db)?;
        if !wal.is_empty() {
            std::fs::write(suffixed(&p, "-wal"), wal)?;
        }
        let hex: String = key.iter().map(|b| format!("{b:02x}")).collect();
        self.conn.execute(
            &format!("ATTACH DATABASE ?1 AS {alias} KEY ?2"),
            params![p.to_string_lossy(), format!("x'{hex}'")],
        )?;
        let ok = self.conn.query_row(
            &format!("SELECT count(*) FROM {alias}.sqlite_master"),
            [],
            |r| r.get::<_, i64>(0),
        );
        if ok.is_err() {
            self.done(alias, &p);
            return Err(Error::WrongKey);
        }
        Ok(p)
    }

    fn done(&self, alias: &str, p: &Path) {
        let _ = self.conn.execute(&format!("DETACH DATABASE {alias}"), []);
        for s in ["", "-wal", "-shm", "-journal"] {
            let _ = std::fs::remove_file(suffixed(p, s));
        }
    }
}

const SCHEMA: &str = "
CREATE TABLE NTChatRoom (chatId INTEGER, linkId INTEGER, type INTEGER, chatName TEXT, imageUrl TEXT,
  hidden INTEGER, lastUpdatedAt INTEGER, lastSeenLogId INTEGER, countOfNewMessage INTEGER,
  activeMembersCount INTEGER, displayMemberIds BLOB, directChatMemberUserId INTEGER,
  watermarkKeys BLOB, watermarkValues BLOB);
CREATE TABLE NTUser (userId INTEGER, linkId INTEGER, friendNickName TEXT, nickName TEXT,
  displayName TEXT, profileImageUrl TEXT);
CREATE TABLE NTOpenLink (linkId INTEGER, userId INTEGER, linkName TEXT, linkImageUrl TEXT);
CREATE TABLE NTChatMessage (chatId INTEGER, logId INTEGER, authorId INTEGER, type INTEGER,
  message TEXT, attachment TEXT, sentAt INTEGER, encDeleted INTEGER, revision INTEGER, extra TEXT);
";
const INDEXES: &str = "
CREATE INDEX room_id ON NTChatRoom (chatId);
CREATE INDEX user_id ON NTUser (userId, linkId);
CREATE INDEX msg_id ON NTChatMessage (chatId, logId);
CREATE INDEX msg_sent ON NTChatMessage (sentAt);
";

/// Room type names as numbers of the Mac app (which the queries use).
fn room_type(name: &str) -> i64 {
    match name {
        "DirectChat" => 0,
        "MultiChat" => 1,
        "PlusChat" => 2,
        "OD" => 3,
        "OM" => 4,
        "MemoChat" => 5,
        _ => 9999,
    }
}

fn bplist(v: &[i64]) -> Vec<u8> {
    let mut out = Vec::new();
    plist::to_writer_binary(&mut out, &v.to_vec()).expect("in-memory write");
    out
}

const DELETED: i64 = 16384;
/// Originals of messages not deleted are kept this long after sending (deleting for everyone is only
/// possible shortly after). Originals of deleted messages are kept for good.
const KEEP_SECS: i64 = 7 * 86400;

type Original = (Option<String>, Option<String>, i64);

/// Text and attachment of recent messages seen in earlier snapshots, so a message deleted later
/// can still be shown, and deleted rows whose original was looked for in vain. Originals are also
/// kept in `file` (SQLCipher, key derived from the recipe) so they survive restarts; those of
/// deleted messages go to its `deleted` table and are never dropped (`kept`).
struct Seen {
    path: PathBuf,
    file: Connection,
    originals: HashMap<(i64, i64), Original>,
    kept: HashSet<(i64, i64)>,
    lost: HashSet<(i64, i64)>,
}

static SEEN: Mutex<Option<Seen>> = Mutex::new(None);

impl Seen {
    /// Opens (or starts over) the originals file; a file of another account is replaced.
    fn load(path: &Path, recipe: &[u8; 32]) -> Result<Seen> {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(recipe).expect("any key length");
        mac.update(b"1peek-originals");
        let hex: String = mac
            .finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let open = || -> Result<Connection> {
            let c = Connection::open(path)?;
            c.pragma_update(None, "key", format!("x'{hex}'"))?;
            c.execute_batch(
                "CREATE TABLE IF NOT EXISTS original (chatId INTEGER, logId INTEGER, message TEXT,
                   attachment TEXT, sentAt INTEGER, PRIMARY KEY (chatId, logId)) WITHOUT ROWID;
                 CREATE TABLE IF NOT EXISTS deleted (chatId INTEGER, logId INTEGER, message TEXT,
                   attachment TEXT, sentAt INTEGER, PRIMARY KEY (chatId, logId)) WITHOUT ROWID;",
            )?;
            Ok(c)
        };
        let file = match open() {
            Ok(c) => c,
            Err(_) => {
                let _ = std::fs::remove_file(path);
                open()?
            }
        };
        let rows = |table: &str| -> Result<Vec<((i64, i64), Original)>> {
            Ok(file
                .prepare(&format!("SELECT chatId, logId, message, attachment, sentAt FROM {table}"))?
                .query_map([], |r| {
                    Ok(((r.get(0)?, r.get(1)?), (r.get(2)?, r.get(3)?, r.get(4)?)))
                })?
                .collect::<rusqlite::Result<_>>()?)
        };
        let mut originals: HashMap<_, _> = rows("original")?.into_iter().collect();
        let deleted = rows("deleted")?;
        let kept = deleted.iter().map(|(k, _)| *k).collect();
        originals.extend(deleted);
        Ok(Seen {
            path: path.to_owned(),
            file,
            originals,
            kept,
            lost: HashSet::new(),
        })
    }

    /// Remembers an original in memory and in the file.
    fn keep(&mut self, k: (i64, i64), v: Original) -> Result<()> {
        if self.originals.get(&k) != Some(&v) {
            self.file.execute(
                "INSERT OR REPLACE INTO original VALUES (?1, ?2, ?3, ?4, ?5)",
                params![k.0, k.1, v.0, v.1, v.2],
            )?;
            self.originals.insert(k, v);
        }
        Ok(())
    }

    /// Keeps the original of a message deleted for everyone for good.
    fn keep_deleted(&mut self, k: (i64, i64), v: Original) -> Result<()> {
        if !self.kept.contains(&k) {
            self.file.execute(
                "INSERT OR REPLACE INTO deleted VALUES (?1, ?2, ?3, ?4, ?5)",
                params![k.0, k.1, v.0, v.1, v.2],
            )?;
            self.kept.insert(k);
            self.originals.insert(k, v);
        }
        Ok(())
    }
}

/// `keep` is where originals of recent messages are stored between runs (1Peek's own data folder).
pub(crate) fn open(acc: &WinAccount, tmp_dir: &Path, keep: &Path) -> Result<Snapshot> {
    let keys = file_keys(acc)?;
    let conn = Connection::open_with_flags(
        ":memory:",
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.execute_batch(SCHEMA)?;
    let mut scratch = Scratch {
        conn: &conn,
        dir: tmp_dir,
        seq: 0,
    };
    let load = |scratch: &mut Scratch, rel: &str, f: &mut dyn FnMut(&Connection) -> Result<()>| {
        let key = keys.get(rel).ok_or(Error::DbNotFound)?;
        let src: PathBuf = rel.split('\\').fold(acc.dir.clone(), |p, c| p.join(c));
        let (db, wal) = read_db(&src)?.ok_or(Error::DbNotFound)?;
        let p = scratch.attach("src", &db, &wal, key)?;
        let r = f(scratch.conn);
        scratch.done("src", &p);
        r
    };

    let mut me = 0;
    load(&mut scratch, "chat_data\\chatListInfo.edb", &mut |c| {
        me = load_rooms(c)?;
        Ok(())
    })?;
    load(&mut scratch, "talkUser.edb", &mut |c| {
        c.execute_batch(
            "INSERT INTO NTUser SELECT userId, coalesce(linkId, 0), '', coalesce(nickname, ''), '',
               coalesce(imageUrl, '') FROM src.Profiles GROUP BY userId, coalesce(linkId, 0)",
        )?;
        Ok(())
    })?;
    // Missing until the first open chat.
    match load(&mut scratch, "chat_data\\openLinkListInfo.edb", &mut |c| {
        c.execute_batch(
            "INSERT INTO NTOpenLink SELECT linkId, coalesce(hostUserId, 0), coalesce(linkName, ''),
               coalesce(linkImageUrl, '') FROM src.openLinkList",
        )?;
        Ok(())
    }) {
        Err(Error::DbNotFound) => {}
        r => r?,
    }

    let mut guard = SEEN.lock().unwrap();
    if guard.as_ref().is_none_or(|s| s.path != keep) {
        *guard = Some(Seen::load(keep, &acc.recipe)?);
    }
    let seen = guard.as_mut().expect("loaded above");
    seen.file.execute_batch("BEGIN")?;
    let r = merge_chats(&conn, &mut scratch, seen, &keys, acc);
    seen.file
        .execute_batch(if r.is_ok() { "COMMIT" } else { "ROLLBACK" })?;
    r?;
    drop(guard);
    // Deleted rows whose original never reached this PC hold ciphertext.
    conn.execute_batch(
        "UPDATE NTChatMessage SET message = NULL, attachment = NULL WHERE encDeleted = 1;",
    )?;
    conn.execute_batch(INDEXES)?;
    conn.execute_batch("PRAGMA query_only = 1;")?;
    Ok(Snapshot::in_memory(conn, me))
}

/// Copies every room's messages into `NTChatMessage`, restoring and remembering originals.
fn merge_chats(
    conn: &Connection,
    scratch: &mut Scratch,
    seen: &mut Seen,
    keys: &HashMap<String, [u8; 32]>,
    acc: &WinAccount,
) -> Result<()> {
    let mut chats: Vec<(&String, i64)> = keys
        .keys()
        .filter_map(|rel| {
            let id = rel
                .strip_prefix("chat_data\\chatLogs_")?
                .strip_suffix(".edb")?;
            Some((rel, id.parse().ok()?))
        })
        .collect();
    chats.sort();
    for (rel, chat_id) in chats {
        let src: PathBuf = rel.split('\\').fold(acc.dir.clone(), |p, c| p.join(c));
        let Some((db, wal)) = read_db(&src)? else {
            continue;
        };
        let key = &keys[rel];
        let p = scratch.attach("src", &db, &wal, key)?;
        let r = conn.execute(
            "INSERT INTO NTChatMessage (chatId, logId, authorId, type, message, attachment, sentAt, encDeleted, revision, extra)
             SELECT ?1, l.logId, l.authorId, l.type, l.message, l.attachment, CAST(l.sendAt AS INTEGER),
                    coalesce(l.is_encrypt_delete_msg, 0), coalesce(l.revision, 0),
                    CASE WHEN h.message IS NOT NULL AND h.message <> '' THEN
                      json_object('modifyHistory', json_object('initMessage', h.message)) END
             FROM src.chatLogs l
             LEFT JOIN src.chatlogHistory h ON h.logId = l.logId AND h.revision = 0",
            [chat_id],
        );
        scratch.done("src", &p);
        r?;
        restore_deleted(scratch, seen, chat_id, &db, &wal, key)?;
    }
    remember(conn, seen)
}

/// Fills `NTChatRoom`; returns my user id (the memo room's member, else the most common member).
fn load_rooms(c: &Connection) -> Result<i64> {
    let mut members: HashMap<i64, Vec<(i64, i64)>> = HashMap::new();
    let mut count: HashMap<i64, u32> = HashMap::new();
    let mut stmt = c.prepare(
        "SELECT chatId, userId, coalesce(watermark, 0) FROM src.chatMembers WHERE coalesce(isActive, 1) != 0",
    )?;
    for r in stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))? {
        let (chat, user, wm): (i64, i64, i64) = r?;
        members.entry(chat).or_default().push((user, wm));
        *count.entry(user).or_default() += 1;
    }
    let memo: Option<i64> = c
        .query_row(
            "SELECT chatId FROM src.chatRoomList WHERE type = 'MemoChat' LIMIT 1",
            [],
            |r| r.get(0),
        )
        .ok();
    let me = memo
        .and_then(|m| members.get(&m)?.first().map(|x| x.0))
        .or_else(|| {
            count
                .iter()
                .max_by_key(|(id, n)| (**n, **id))
                .map(|(id, _)| *id)
        })
        .unwrap_or(0);

    let mut stmt = c.prepare(
        "SELECT chatId, coalesce(type, ''), coalesce(linkId, 0), coalesce(chatRoomTitle, ''),
                coalesce(newMessageCount, 0), coalesce(activeMembersCount, 0), coalesce(directChatMemberId, 0),
                coalesce(titleDisplayMembers, ''), coalesce(lastUpdatedAt, 0), coalesce(chatRoomImageUrl, '')
         FROM src.chatRoomList",
    )?;
    let mut ins = c.prepare(
        "INSERT INTO NTChatRoom VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, i64>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, i64>(4)?,
            r.get::<_, i64>(5)?,
            r.get::<_, i64>(6)?,
            r.get::<_, String>(7)?,
            r.get::<_, i64>(8)?,
            r.get::<_, String>(9)?,
        ))
    })?;
    for r in rows {
        let (chat, typ, link, title, unread, active, direct, display, updated, image) = r?;
        let shown: Vec<i64> = display
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .filter(|&id| id != me)
            .collect();
        let m = members.get(&chat).map(Vec::as_slice).unwrap_or_default();
        let my_wm = m.iter().find(|x| x.0 == me).map_or(0, |x| x.1);
        let (keys, values): (Vec<i64>, Vec<i64>) = m.iter().copied().unzip();
        let blob = |v: &[i64]| (!v.is_empty()).then(|| bplist(v));
        ins.execute(params![
            chat,
            link,
            room_type(&typ),
            title,
            image,
            updated,
            my_wm,
            unread,
            active,
            blob(&shown),
            direct,
            blob(&keys),
            blob(&values),
        ])?;
    }
    Ok(me)
}

/// Keeps recent originals and forgets old ones (except those of deleted messages).
fn remember(conn: &Connection, seen: &mut Seen) -> Result<()> {
    let since = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
        - KEEP_SECS;
    let kept = &seen.kept;
    seen.originals.retain(|k, v| v.2 >= since || kept.contains(k));
    seen.file
        .execute("DELETE FROM original WHERE sentAt < ?1", [since])?;
    let mut stmt = conn.prepare(&format!(
        "SELECT chatId, logId, message, attachment, sentAt FROM NTChatMessage
         WHERE sentAt >= ?1 AND encDeleted = 0 AND type > 0 AND type < {DELETED}"
    ))?;
    for r in stmt.query_map([since], |r| {
        Ok(((r.get(0)?, r.get(1)?), (r.get(2)?, r.get(3)?, r.get(4)?)))
    })? {
        let (k, v) = r?;
        seen.keep(k, v)?;
    }
    Ok(())
}

#[derive(Clone)]
enum Row {
    Absent,
    Plain(Option<String>, Option<String>),
    Encrypted,
}

/// Puts back the original of rows deleted for everyone: from memory if seen before, else from
/// the newest WAL commit where the row still held its text (binary search over commits).
fn restore_deleted(
    scratch: &mut Scratch,
    seen: &mut Seen,
    chat_id: i64,
    db: &[u8],
    wal: &[u8],
    key: &[u8; 32],
) -> Result<()> {
    let conn = scratch.conn;
    let ids: Vec<i64> = conn
        .prepare("SELECT logId FROM NTChatMessage WHERE chatId = ?1 AND encDeleted = 1")?
        .query_map([chat_id], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    let put = |log_id: i64, message: &Option<String>, attachment: &Option<String>| {
        conn.execute(
            "UPDATE NTChatMessage SET message = ?3, attachment = ?4, encDeleted = 0
             WHERE chatId = ?1 AND logId = ?2",
            params![chat_id, log_id, message, attachment],
        )
    };
    let mut todo = Vec::new();
    for id in ids {
        if let Some(v) = seen.originals.get(&(chat_id, id)).cloned() {
            put(id, &v.0, &v.1)?;
            seen.keep_deleted((chat_id, id), v)?;
        } else if !seen.lost.contains(&(chat_id, id)) {
            todo.push(id);
        }
    }
    if todo.is_empty() {
        return Ok(());
    }
    let ends = commit_ends(wal);
    let mut cache: HashMap<usize, HashMap<i64, Row>> = HashMap::new();
    let mut state = |k: usize, scratch: &mut Scratch| -> Result<HashMap<i64, Row>> {
        if let Some(s) = cache.get(&k) {
            return Ok(s.clone());
        }
        let p = scratch.attach("old", db, &wal[..ends[k]], key)?;
        let mut out = HashMap::new();
        let r = (|| -> Result<()> {
            let mut stmt = scratch.conn.prepare(
                "SELECT type, message, attachment, coalesce(is_encrypt_delete_msg, 0)
                 FROM old.chatLogs WHERE logId = ?1",
            )?;
            for &id in &todo {
                let row = stmt
                    .query_row([id], |r| {
                        Ok((
                            r.get::<_, i64>(0)?,
                            r.get(1)?,
                            r.get(2)?,
                            r.get::<_, i64>(3)?,
                        ))
                    })
                    .ok();
                out.insert(
                    id,
                    match row {
                        None => Row::Absent,
                        Some((t, m, a, 0)) if t < DELETED => Row::Plain(m, a),
                        Some(_) => Row::Encrypted,
                    },
                );
            }
            Ok(())
        })();
        scratch.done("old", &p);
        r?;
        cache.insert(k, out.clone());
        Ok(out)
    };
    for &id in &todo {
        // Rows go absent → plain → encrypted over the commits; find the first encrypted one.
        let (mut lo, mut hi) = (0, ends.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            match state(mid, scratch)?.remove(&id) {
                Some(Row::Encrypted) => hi = mid,
                _ => lo = mid + 1,
            }
        }
        let found = match lo.checked_sub(1) {
            Some(k) => match state(k, scratch)?.remove(&id) {
                Some(Row::Plain(m, a)) => Some((m, a)),
                _ => None,
            },
            None => None,
        };
        match found {
            Some((m, a)) => {
                put(id, &m, &a)?;
                let sent: i64 = conn.query_row(
                    "SELECT sentAt FROM NTChatMessage WHERE chatId = ?1 AND logId = ?2",
                    params![chat_id, id],
                    |r| r.get(0),
                )?;
                seen.keep_deleted((chat_id, id), (m, a, sent))?;
            }
            None => {
                seen.lost.insert((chat_id, id));
            }
        }
    }
    Ok(())
}

/// Byte length of the WAL up to and including each commit frame of its current generation.
fn commit_ends(wal: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    if wal.len() < 32 {
        return out;
    }
    let page = u32::from_be_bytes(wal[8..12].try_into().unwrap()) as usize;
    if !(512..=65536).contains(&page) {
        return out;
    }
    let salt = &wal[16..24];
    let mut off = 32;
    while off + 24 + page <= wal.len() {
        let h = &wal[off..off + 24];
        if &h[8..16] != salt {
            break;
        }
        off += 24 + page;
        if h[4..8] != [0; 4] {
            out.push(off);
        }
    }
    out
}

#[cfg(windows)]
pub use sys::{device_keys, read_recipe};

#[cfg(windows)]
mod sys {
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

    use rayon::prelude::*;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, PAGE_GUARD, PAGE_NOACCESS,
        VirtualQueryEx,
    };
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ,
    };

    use super::{device_key, profile_key, read_shared};
    use crate::{Error, Result};

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn reg(key: &str, value: &str) -> Option<String> {
        let (k, v) = (wide(key), wide(value));
        let mut buf = vec![0u16; 512];
        let mut len = (buf.len() * 2) as u32;
        // SAFETY: valid NUL-terminated strings and a buffer of `len` bytes.
        let r = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                k.as_ptr(),
                v.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut len,
            )
        };
        if r != 0 {
            return None;
        }
        buf.truncate((len as usize / 2).saturating_sub(1));
        Some(String::from_utf16_lossy(&buf))
    }

    /// `device_key` candidates of this PC from KakaoTalk's registry values (registry read only).
    pub fn device_keys() -> Result<Vec<String>> {
        const BASE: &str = r"Software\Kakao\KakaoTalk\DeviceInfo";
        let last = reg(BASE, "Last").ok_or(Error::NoUuid)?;
        let key = format!(r"{BASE}\{last}");
        let get = |v: &str| reg(&key, v).ok_or(Error::NoUuid);
        let (uuid, model) = (get("sys_uuid")?, get("hdd_model")?);
        let mut out = vec![device_key(&uuid, &model, &get("hdd_serial")?)];
        if let Some(s) = reg(&key, "hdd_serial_v2") {
            let k = device_key(&uuid, &model, &s);
            if !out.contains(&k) {
                out.push(k);
            }
        }
        Ok(out)
    }

    struct Handle(HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: an open handle owned by this wrapper.
            unsafe { CloseHandle(self.0) };
        }
    }

    fn kakao_pids() -> Vec<u32> {
        // SAFETY: plain snapshot of the process list.
        let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snap == INVALID_HANDLE_VALUE {
            return Vec::new();
        }
        let snap = Handle(snap);
        let mut e: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut out = Vec::new();
        // SAFETY: `e` is a properly sized entry.
        let mut ok = unsafe { Process32FirstW(snap.0, &mut e) } != 0;
        while ok {
            let n = e
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(e.szExeFile.len());
            if String::from_utf16_lossy(&e.szExeFile[..n]).eq_ignore_ascii_case("KakaoTalkUI.exe") {
                out.push(e.th32ProcessID);
            }
            // SAFETY: as above.
            ok = unsafe { Process32NextW(snap.0, &mut e) } != 0;
        }
        out
    }

    /// Whether KakaoTalk (the Windows app) is running.
    pub fn kakao_running() -> bool {
        !kakao_pids().is_empty()
    }

    const CHUNK: usize = 16 << 20;

    /// Finds the account's recipe in the running KakaoTalk's memory (read only): every aligned
    /// 32-byte value is tried on `profile.dat`. Returns it with the matching device key.
    pub fn read_recipe(
        dir: &Path,
        devices: &[String],
        progress: impl Fn(f32) + Sync,
        cancel: &AtomicBool,
    ) -> Result<([u8; 32], String)> {
        let pids = kakao_pids();
        if pids.is_empty() {
            return Err(Error::KakaoNotRunning);
        }
        let profile = read_shared(&dir.join("profile.dat"))?;
        for pid in pids {
            // SAFETY: plain call; the handle is closed by `Handle`.
            let h = unsafe { OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid) };
            if h.is_null() {
                continue;
            }
            let h = Handle(h);
            let mut regions = Vec::new();
            let mut addr = 0usize;
            loop {
                let mut mb: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
                // SAFETY: `mb` is a valid out-buffer of the given size.
                let n = unsafe {
                    VirtualQueryEx(
                        h.0,
                        addr as *const _,
                        &mut mb,
                        size_of::<MEMORY_BASIC_INFORMATION>(),
                    )
                };
                if n == 0 {
                    break;
                }
                let base = mb.BaseAddress as usize;
                if mb.State == MEM_COMMIT
                    && mb.Type == MEM_PRIVATE
                    && mb.Protect & (PAGE_GUARD | PAGE_NOACCESS) == 0
                {
                    regions.push((base, mb.RegionSize));
                }
                match base.checked_add(mb.RegionSize) {
                    Some(next) if next > addr => addr = next,
                    _ => break,
                }
            }
            let total: usize = regions.iter().map(|r| r.1).sum::<usize>().max(1);
            let done = AtomicU64::new(0);
            let mut buf = vec![0u8; CHUNK + 32];
            for (base, size) in regions {
                let mut off = 0;
                while off < size {
                    if cancel.load(Relaxed) {
                        return Err(Error::Cancelled);
                    }
                    let len = (size - off).min(CHUNK);
                    let mut got = 0usize;
                    // SAFETY: reads into our own buffer of at least `len` bytes.
                    let ok = unsafe {
                        ReadProcessMemory(
                            h.0,
                            (base + off) as *const _,
                            buf.as_mut_ptr().cast(),
                            len,
                            &mut got,
                        )
                    } != 0;
                    if ok && let Some(hit) = find(&buf[..got], &profile, devices) {
                        return Ok(hit);
                    }
                    off += len;
                    let d = done.fetch_add(len as u64, Relaxed) + len as u64;
                    progress((d as f32 / total as f32).min(1.0));
                }
            }
        }
        Err(Error::NoAccount)
    }

    fn find(mem: &[u8], profile: &[u8], devices: &[String]) -> Option<([u8; 32], String)> {
        if mem.len() < 32 {
            return None;
        }
        (0..=(mem.len() - 32) / 8)
            .into_par_iter()
            .find_map_any(|j| {
                let i = j * 8;
                let c: [u8; 32] = mem[i..i + 32].try_into().unwrap();
                if c.iter().filter(|&&b| b == 0).count() > 2 {
                    return None;
                }
                devices
                    .iter()
                    .find(|d| profile_key(profile, &c, d).is_some())
                    .map(|d| (c, d.clone()))
            })
    }
}

#[cfg(windows)]
pub use sys::kakao_running;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_device_key() {
        assert_eq!(
            device_key("0A1B2C3D-4E5F-6071-8293-A4B5C6D7E8F9", "Disk", "SERIAL01"),
            "qrQBgkV3N0eW4x7ngfocL6dyBe5xBYKH1sucZLf+YopOTkH1WNkr2FcPjoW501yy0VgFce0NkrKHHj2/kCjvFA=="
        );
    }

    #[test]
    fn rfc3394_unwrap() {
        // RFC 3394 4.6: 256-bit key data with a 256-bit KEK.
        let kek: [u8; 32] = (0u8..32).collect::<Vec<_>>().try_into().unwrap();
        let wrapped =
            hex("28C9F404C4B810F4CBCCB35CFB87F8263F5786E2D80ED326CBC7F0E71A99F43BFB988B9B7A02DD21");
        assert_eq!(
            unwrap_key(&kek, &wrapped).unwrap(),
            hex("00112233445566778899AABBCCDDEEFF000102030405060708090A0B0C0D0E0F")
        );
        let mut bad = wrapped.clone();
        bad[5] ^= 1;
        assert!(unwrap_key(&kek, &bad).is_none());
    }

    #[test]
    fn originals_file_of_another_account_starts_over() {
        let p = std::env::temp_dir().join(format!("peek-seen-{}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        let mut a = Seen::load(&p, &[1; 32]).unwrap();
        a.keep((1, 2), (Some("x".into()), None, 3)).unwrap();
        drop(a);
        assert_eq!(Seen::load(&p, &[1; 32]).unwrap().originals.len(), 1);
        assert!(Seen::load(&p, &[2; 32]).unwrap().originals.is_empty());
        let _ = std::fs::remove_file(&p);
    }

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn commit_ends_stop_at_other_salt() {
        let page = 512usize;
        let mut wal = vec![0u8; 32];
        wal[8..12].copy_from_slice(&(page as u32).to_be_bytes());
        wal[16..24].copy_from_slice(b"SALTSALT");
        let frame = |commit: u32, salt: &[u8]| {
            let mut f = vec![0u8; 24 + page];
            f[4..8].copy_from_slice(&commit.to_be_bytes());
            f[8..16].copy_from_slice(salt);
            f
        };
        wal.extend(frame(0, b"SALTSALT"));
        wal.extend(frame(2, b"SALTSALT"));
        wal.extend(frame(3, b"SALTSALT"));
        wal.extend(frame(4, b"OLDSALT!"));
        let f = 24 + page;
        assert_eq!(commit_ends(&wal), vec![32 + 2 * f, 32 + 3 * f]);
        assert!(commit_ends(&wal[..20]).is_empty());
    }
}
